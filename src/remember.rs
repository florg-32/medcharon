mod data;

use dioxus::prelude::*;
use itertools::Itertools;
use strum::IntoEnumIterator;

#[derive(Clone, Debug)]
pub struct RememberGame {
    pub cards: Vec<Card>,
    pub questions: Vec<Question>,
}

impl RememberGame {
    pub fn new(rng: &mut fastrand::Rng) -> Self {
        let mut cards: Vec<Card> = Vec::new();
        while cards.len() < 8 {
            let card = Card::new(rng);
            if cards.iter().all(|c| c.image != card.image) {
                cards.push(card);
            }
        }
        let mut questions: Vec<Question> = Vec::new();
        while questions.len() < 25 {
            let question = Question::from_cards(&cards, rng);
            if !questions
                .iter()
                .any(|q| (&q.text, &q.image) == (&question.text, &question.image))
            {
                questions.push(question);
            }
        }
        Self { cards, questions }
    }
}

/// Question types modelled after the MedAT "Gedächtnis und Merkfähigkeit" subtest
#[derive(strum::EnumIter, Debug, Clone, Copy, PartialEq)]
enum QuestionType {
    /// "Welche Blutgruppe hat die Person, die aus Kroatien kommt?"
    AfromB,
    /// Like [`Self::AfromB`], but the person is shown as a picture
    AFromImage,
    /// Like [`Self::AfromB`], but the answers are pictures
    ImageFromA,
    /// "Wie heißt die Person, die Medikamente nimmt und die Blutgruppe B hat?"
    TwoCriteria,
    /// "Wie heißt die Person, deren Nummer mit 9 endet?"
    IdDigits,
    /// "Wie heißt die Person, die als einzige gegen Nüsse allergisch ist?"
    SingleAllergy,
}

/// Answer E of every MedAT question
const NONE_CORRECT: &str = "Keine der Antwortmöglichkeiten ist richtig.";

#[derive(Clone, Debug)]
pub struct Question {
    text: String,
    image: Option<String>,
    answers: Vec<String>,
    image_answers: bool,
    /// Equal to `answers.len()` if [`NONE_CORRECT`] is the correct answer
    pub correct_index: usize,
}

impl Question {
    fn from_cards(cards: &[Card], rng: &mut fastrand::Rng) -> Self {
        loop {
            let kind = rng.choice(QuestionType::iter()).unwrap();
            // Retry the same kind, so that kinds which often fail are not underrepresented
            if let Some(question) = (0..20).find_map(|_| Self::try_from_cards(kind, cards, rng)) {
                return question;
            }
        }
    }

    fn try_from_cards(kind: QuestionType, cards: &[Card], rng: &mut fastrand::Rng) -> Option<Self> {
        use CardField::{Image, Name};
        use QuestionType::*;

        // Wrong answers are taken from the front of `pool`, so it should be ordered by preference
        let (text, image, correct, pool) = match kind {
            AfromB | AFromImage | ImageFromA => {
                let (a, b) = match kind {
                    AfromB => (CardField::random_text(rng), CardField::random_text(rng)),
                    AFromImage => (CardField::random_text(rng), Image),
                    _ => (Image, CardField::random_text(rng)),
                };
                let card = rng.choice(cards).unwrap();
                if a == b || cards.iter().filter(|c| c.field(b) == card.field(b)).count() > 1 {
                    return None;
                }
                let image = (b == Image).then(|| card.image.clone());
                (
                    a.question_about(card, &[b]),
                    image,
                    card.field(a),
                    distractors(a, cards, rng),
                )
            }
            TwoCriteria => {
                let card = rng.choice(cards).unwrap();
                let matches = |c: &Card, fields: &[CardField]| {
                    fields.iter().all(|&f| c.field(f) == card.field(f))
                };
                // Neither criterion may identify the person on its own
                let shared = CardField::iter().filter(|&f| {
                    f != Image && cards.iter().filter(|c| matches(c, &[f])).count() > 1
                });
                let known = rng.choose_multiple(shared, 2);
                let a = CardField::random_text(rng);
                if known.len() < 2
                    || known.contains(&a)
                    || cards.iter().filter(|c| matches(c, &known)).count() > 1
                {
                    return None;
                }
                (
                    a.question_about(card, &known),
                    None,
                    card.field(a),
                    distractors(a, cards, rng),
                )
            }
            IdDigits => {
                let card = rng.choice(cards).unwrap();
                let (part, verb) = if rng.bool() {
                    let part = (1..=2)
                        .map(|n| &card.id[..n])
                        .find(|p| cards.iter().filter(|c| c.id.starts_with(p)).count() == 1)?;
                    (part, "beginnt")
                } else {
                    let part = (1..=2)
                        .map(|n| &card.id[card.id.len() - n..])
                        .find(|p| cards.iter().filter(|c| c.id.ends_with(p)).count() == 1)?;
                    (part, "endet")
                };
                let text = format!("Wie heißt die Person, deren Nummer mit {part} {verb}?");
                (text, None, card.name.clone(), distractors(Name, cards, rng))
            }
            SingleAllergy => {
                let card = rng.choice(cards).unwrap();
                let allergy = *rng.choice(&card.allergies)?;
                if cards
                    .iter()
                    .filter(|c| c.allergies.contains(&allergy))
                    .count()
                    > 1
                {
                    return None;
                }
                let text = format!(
                    "Wie heißt die Person, die als einzige gegen {allergy} allergisch ist?"
                );
                (text, None, card.name.clone(), distractors(Name, cards, rng))
            }
        };

        let mut answers: Vec<String> = pool
            .into_iter()
            .filter(|a| *a != correct)
            .unique()
            .take(4)
            .collect();
        // Like in the MedAT, sometimes none of the four answers is correct. This needs enough
        // distractors, so it never happens for e.g. blood types, of which there are only four.
        let none_correct = answers.len() == 4 && rng.usize(..5) == 0;
        if !none_correct {
            answers.truncate(3);
            answers.push(correct.clone());
        }
        rng.shuffle(&mut answers);
        Some(Self {
            text,
            image,
            correct_index: answers
                .iter()
                .position(|a| *a == correct)
                .unwrap_or(answers.len()),
            answers,
            image_answers: kind == ImageFromA,
        })
    }

    pub fn as_component(
        &self,
        index: usize,
        mut selected: Signal<Option<usize>>,
        reveal: bool,
    ) -> Element {
        let none_index = self.answers.len();
        rsx! {
            article { style: "margin: 0;",
                header { style: "font-weight: bold;", "{index}. {self.text}" }
                if let Some(image) = &self.image {
                    img {
                        src: "{image}",
                        style: "display: block; height: 8rem; margin: 0 auto 1rem;",
                    }
                }
                fieldset { style: "margin: 0;",
                    div { style:
                        if self.image_answers {
                            "display: flex; justify-content: space-around;"
                        },
                        for (i, answer) in self.answers.iter().enumerate() {
                            label {
                                input {
                                    r#type: "radio",
                                    name: "rq{index}",
                                    onchange: move |_| selected.set(Some(i)),
                                    aria_invalid: reveal.then_some(selected() == Some(i) && i != self.correct_index),
                                }
                                if self.image_answers {
                                    img {
                                        src: "{answer}",
                                        style:
                                        if reveal && i == self.correct_index {
                                            "height: 5rem; outline: 3px solid var(--pico-ins-color);"
                                        } else {
                                            "height: 5rem;"
                                        },
                                    }
                                } else if reveal && i == self.correct_index {
                                    strong { "{answer}" }
                                } else {
                                    "{answer}"
                                }
                            }
                        }
                    }
                    // Pointless for questions with fewer options, like Ja/Nein
                    if self.answers.len() == 4 {
                        label {
                            input {
                                r#type: "radio",
                                name: "rq{index}",
                                onchange: move |_| selected.set(Some(none_index)),
                                aria_invalid: reveal.then_some(selected() == Some(none_index) && none_index != self.correct_index),
                            }
                            if reveal && none_index == self.correct_index {
                                strong { "{NONE_CORRECT}" }
                            } else {
                                "{NONE_CORRECT}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Values of the cards first, followed by random ones
fn distractors(field: CardField, cards: &[Card], rng: &mut fastrand::Rng) -> Vec<String> {
    let mut pool: Vec<String> = cards.iter().map(|c| c.field(field)).collect();
    rng.shuffle(&mut pool);
    pool.extend(std::iter::repeat_with(|| Card::new(rng).field(field)).take(20));
    pool
}

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    image: String,
    name: String,
    birthday: String,
    medicine: bool,
    bloodtype: BloodType,
    allergies: Vec<&'static str>,
    id: String,
    country: &'static str,
}

impl Card {
    fn new(rng: &mut fastrand::Rng) -> Self {
        const CONSONANTS: &[u8] = b"BDFGHKLMNPRSTVWZ";
        const VOWELS: &[u8] = b"AEIOU";
        let allergy_count = rng.usize(0..5);
        Self {
            image: format!("{}/{}.jpg", asset!("assets/people"), rng.u8(1..=100)),
            name: [
                CONSONANTS, VOWELS, CONSONANTS, CONSONANTS, VOWELS, CONSONANTS,
            ]
            .iter()
            .map(|set| *rng.choice(*set).unwrap() as char)
            .collect(),
            birthday: format!("{}. {}", rng.u32(1..31), rng.choice(data::MONTHS).unwrap()),
            medicine: rng.bool(),
            bloodtype: rng.choice(BloodType::iter()).unwrap(),
            allergies: rng.choose_multiple(data::ALLERGIES.iter().copied(), allergy_count),
            id: (0..5).map(|_| rng.digit(10)).collect(),
            country: rng.choice(data::COUNTRIES).unwrap(),
        }
    }

    fn field(&self, field: CardField) -> String {
        match field {
            CardField::Name => self.name.clone(),
            CardField::Birthday => self.birthday.clone(),
            CardField::Medicine => if self.medicine { "Ja" } else { "Nein" }.to_string(),
            CardField::Bloodtype => self.bloodtype.to_string(),
            CardField::Allergies if self.allergies.is_empty() => "Keine".to_string(),
            CardField::Allergies => self.allergies.join(", "),
            CardField::Id => self.id.clone(),
            CardField::Country => self.country.to_string(),
            CardField::Image => self.image.clone(),
        }
    }

    pub fn as_component(&self) -> Element {
        rsx! {
            article { style: "display: grid; grid-template-columns: 1fr 3fr; gap: 1em; align-items: center; justify-items: center;",
                img { src: "{self.image}", style: "object-fit: contain;" }
                table {
                    for field in CardField::iter().filter(|f| *f != CardField::Image) {
                        tr {
                            td { "{field}" }
                            td { style: if field == CardField::Allergies { "height: 2lh;" },
                                {self.field(field)}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(strum::EnumIter, strum::Display, Debug, Clone, Copy, PartialEq)]
enum CardField {
    Name,
    #[strum(to_string = "Geburtstag")]
    Birthday,
    #[strum(to_string = "Medikamente")]
    Medicine,
    #[strum(to_string = "Blutgruppe")]
    Bloodtype,
    #[strum(to_string = "Allergien")]
    Allergies,
    #[strum(to_string = "Nummer")]
    Id,
    #[strum(to_string = "Land")]
    Country,
    #[strum(to_string = "Bild")]
    Image,
}

impl CardField {
    fn random_text(rng: &mut fastrand::Rng) -> Self {
        rng.choice(
            Self::iter()
                .filter(|f| *f != Self::Image)
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }

    /// Asks for `self` of the person identified by all of its `known` fields
    fn question_about(self, card: &Card, known: &[CardField]) -> String {
        let start = match self {
            CardField::Name => "Wie heißt die Person",
            CardField::Birthday => "Wann hat die Person Geburtstag",
            CardField::Medicine => "Nimmt die Person Medikamente",
            CardField::Bloodtype => "Welche Blutgruppe hat die Person",
            CardField::Allergies => "Welche Allergien hat die Person",
            CardField::Id => "Wie lautet die Nummer der Person",
            CardField::Country => "Aus welchem Land kommt die Person",
            CardField::Image => "Welches Bild zeigt die Person",
        };
        let end = known
            .iter()
            .map(|&field| {
                let value = card.field(field);
                match field {
                    CardField::Name => format!("die {value} heißt"),
                    CardField::Birthday => format!("die am {value} Geburtstag hat"),
                    CardField::Medicine if card.medicine => "die Medikamente nimmt".to_string(),
                    CardField::Medicine => "die keine Medikamente nimmt".to_string(),
                    CardField::Bloodtype => format!("die Blutgruppe {value} hat"),
                    CardField::Allergies if card.allergies.is_empty() => {
                        "die keine Allergien hat".to_string()
                    }
                    CardField::Allergies => format!("die gegen {value} allergisch ist"),
                    CardField::Id => format!("deren Nummer {value} lautet"),
                    CardField::Country => format!("die aus {value} kommt"),
                    CardField::Image => "die auf dem Bild zu sehen ist".to_string(),
                }
            })
            .join(" und ");
        format!("{start}, {end}?")
    }
}

#[derive(strum::EnumIter, strum::Display, Debug, Clone, Copy, PartialEq)]
enum BloodType {
    A,
    B,
    AB,
    Null,
}
