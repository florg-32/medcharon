mod data;
mod questions;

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

/// Answer E of every question
const NONE_CORRECT: &str = "Keine der Antwortmöglichkeiten ist richtig.";

const QUESTION_TYPES: &[QuestionType] = &[
    questions::a_from_b,
    questions::a_from_image,
    questions::image_from_a,
    questions::two_criteria,
    questions::id_digits,
    questions::single_allergy,
];

/// Generates a question from the cards, or `None` if its random choices don't make a valid
/// question. The answers are values of [`Draft::asked`] from the cards and random people.
type QuestionType = fn(&[Card], &mut fastrand::Rng) -> Option<Draft>;

struct Draft {
    text: String,
    /// The person the question is about
    card: Card,
    /// The field of `card` that answers the question
    asked: CardField,
    /// Whether the person's picture is shown with the question
    show_image: bool,
}

#[derive(Clone, Debug)]
pub struct Question {
    text: String,
    image: Option<String>,
    answers: Vec<String>,
    image_answers: bool,
    /// Equal to `answers.len()` if [`NONE_CORRECT`] is the correct answer
    pub correct_index: usize,
    pub card: Card,
}

impl Question {
    fn from_cards(cards: &[Card], rng: &mut fastrand::Rng) -> Self {
        let Draft {
            text,
            card,
            asked,
            show_image,
        } = loop {
            let kind = rng.choice(QUESTION_TYPES).unwrap();
            // Retry the same kind, so that kinds which often fail are not underrepresented
            if let Some(draft) = (0..20).find_map(|_| kind(cards, rng)) {
                break draft;
            }
        };

        // Wrong answers are preferably values of the other cards, then of random people
        let correct = card.field(asked);
        let mut pool: Vec<String> = cards.iter().map(|c| c.field(asked)).collect();
        rng.shuffle(&mut pool);
        pool.extend(std::iter::repeat_with(|| Card::new(rng).field(asked)).take(20));
        let mut answers: Vec<String> = pool
            .into_iter()
            .filter(|a| *a != correct)
            .unique()
            .take(4)
            .collect();

        // sometimes skip this so none is correct
        if !(answers.len() == 4 && rng.usize(..10) == 0) {
            answers.truncate(3);
            answers.push(correct.clone());
        }
        rng.shuffle(&mut answers);
        Self {
            text,
            image: show_image.then(|| card.image.clone()),
            correct_index: answers
                .iter()
                .position(|a| *a == correct)
                .unwrap_or(answers.len()),
            answers,
            image_answers: asked == CardField::Image,
            card,
        }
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
                fieldset { style: "margin: 0; display: flex;",
                    div {
                        style: if self.image_answers {
                            "flex: 1; display: flex; flex-wrap: wrap; justify-content: space-around;"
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
                        if self.answers.len() == 4 {
                            // Below the row of image answers, so it doesn't squeeze them
                            label { style: if self.image_answers { "flex-basis: 100%;" },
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
                    if let Some(image) = &self.image {
                        img {
                            src: "{image}",
                            style: "display: block; height: 8rem; margin: 0 auto 1rem;",
                        }
                    }
                }

                if reveal {
                    {self.card.as_component()}
                }
            }
        }
    }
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
