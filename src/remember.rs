use dioxus::prelude::*;
use strum::IntoEnumIterator;

#[derive(Clone, Debug)]
pub struct RememberGame {
    pub cards: Vec<Card>,
    pub questions: Vec<Question>,
}

impl RememberGame {
    pub fn new(rng: &mut fastrand::Rng) -> Self {
        let cards = Vec::from_fn(8, |_| Card::new(rng));
        let questions = Vec::from_fn(25, |_| Question::from_cards(&cards, rng));
        Self { cards, questions }
    }
}

const ANSWER_COUNT: usize = 4;

#[derive(Clone, Debug)]
pub struct Question {
    question: String,
    answers: Vec<String>,
    pub correct_index: usize,
}

impl Question {
    pub fn from_cards(cards: &[Card], rng: &mut fastrand::Rng) -> Self {
        assert!(!cards.is_empty(), "need at least one card to ask questions");
        loop {
            let kind = rng.choice(QuestionType::iter()).unwrap();
            if let Some(question) = Self::try_from_cards(kind, cards, rng) {
                return question;
            }
        }
    }

    fn try_from_cards(kind: QuestionType, cards: &[Card], rng: &mut fastrand::Rng) -> Option<Self> {
        match kind {
            QuestionType::AfromB => {
                let a = rng.choice(CardField::iter()).unwrap();
                let b = rng
                    .choice(CardField::iter().filter(|b| *b != a).collect::<Vec<_>>())
                    .unwrap();

                let searched_card = rng.choice(cards).unwrap();

                // Ensure there exists a unique answer
                let b_value = searched_card.field(b);
                if cards.iter().filter(|c| c.field(b) == b_value).count() > 1 {
                    return None;
                }

                let question = a.question_from_other(searched_card, b);

                let correct = searched_card.field(a);
                let mut pool: Vec<String> = cards.iter().map(|c| c.field(a)).collect();
                rng.shuffle(&mut pool);
                let random = std::iter::repeat_with(|| Card::new(rng).field(a)).take(50);
                let mut answers = vec![correct.clone()];
                for candidate in pool.into_iter().chain(random) {
                    if answers.len() >= ANSWER_COUNT {
                        break;
                    }
                    if !answers.contains(&candidate) {
                        answers.push(candidate);
                    }
                }
                rng.shuffle(&mut answers);
                let correct_index = answers.iter().position(|x| *x == correct).unwrap();

                Some(Self {
                    question,
                    answers,
                    correct_index,
                })
            }
        }
    }

    pub fn as_component(
        &self,
        index: usize,
        mut selected: Signal<Option<usize>>,
        reveal: bool,
    ) -> Element {
        rsx! {
            article { style: "margin: 0;",
                header { style: "font-weight: bold;", "{index}. {self.question}" }
                fieldset { style: "margin: 0;",
                    for (i, answer) in self.answers.iter().enumerate() {
                        label {
                            input {
                                r#type: "radio",
                                name: "rq{index}",
                                onchange: move |_| selected.set(Some(i)),
                                aria_invalid: reveal
                                    .then_some(selected() == Some(i) && i != self.correct_index),
                            }
                            if reveal && i == self.correct_index {
                                strong { "{answer}" }
                            } else {
                                "{answer}"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn image_path(n: u8) -> String {
    format!("{}/{}.jpg", asset!("assets/people"), n)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub image_path: String,
    pub name: String,
    pub birthday: (u32, String),
    pub medicine: bool,
    pub bloodtype: BloodType,
    pub allergies: Vec<String>,
    pub id: [u8; 5],
    pub country: String,
}

impl Card {
    pub fn new(rng: &mut fastrand::Rng) -> Self {
        let image_path = image_path(rng.u8(1..=100));
        let name = two_syllable_name(rng);

        let birthday = (rng.u32(1..31), rng.choice(MONTHS).unwrap().to_string());
        let medicine = rng.bool();
        let bloodtype = rng.choice(BloodType::iter()).unwrap();

        let allergy_amount = rng.usize(0..5);
        let allergies = rng
            .choose_multiple(ALLERGIES, allergy_amount)
            .into_iter()
            .map(|s| s.to_string())
            .collect();

        let id = core::array::from_fn(|_| rng.u8(0..10));
        let country = rng.choice(COUNTRIES).unwrap().to_string();

        Self {
            image_path,
            name,
            birthday,
            medicine,
            bloodtype,
            allergies,
            id,
            country,
        }
    }

    fn id_string(&self) -> String {
        self.id.iter().map(|n| n.to_string()).collect()
    }

    fn field(&self, field: CardField) -> String {
        match field {
            CardField::Name => self.name.clone(),
            CardField::Birthday => format!("{}. {}", self.birthday.0, self.birthday.1),
            CardField::Medicine => if self.medicine { "Ja" } else { "Nein" }.to_string(),
            CardField::Bloodtype => self.bloodtype.to_string(),
            CardField::Allergies if self.allergies.is_empty() => "Keine".to_string(),
            CardField::Allergies => self.allergies.join(", "),
            CardField::Id => self.id_string(),
            CardField::Country => self.country.clone(),
        }
    }

    pub fn as_component(&self) -> Element {
        rsx! {
            article { style: "display: grid; grid-template-columns: 1fr 3fr; gap: 1em; align-items: center; justify-items: center;",
                img {
                    src: {self.image_path.clone()},
                    style: "object-fit: contain;",
                }
                table {
                    tr {
                        td { "Name" }
                        td { {self.name.clone()} }
                    }
                    tr {
                        td { "Geburtstag" }
                        td { {format!("{}. {}", self.birthday.0, self.birthday.1)} }
                    }
                    tr {
                        td { "Medikamente" }
                        td { {if self.medicine { "Ja" } else { "Nein" }} }
                    }
                    tr {
                        td { "Blutgruppe" }
                        td { {self.bloodtype.to_string()} }
                    }
                    tr {
                        td { "Allergien" }
                        td {
                            div { style: "height: 2lh;", {self.allergies.join(", ")} }
                        }
                    }
                    tr {
                        td { "Nummer" }
                        td { {self.id_string()} }
                    }
                    tr {
                        td { "Land" }
                        td { {self.country.clone()} }
                    }
                }
            }
        }
    }
}

#[derive(strum::EnumIter, Debug, Clone, Copy, PartialEq)]
pub enum QuestionType {
    AfromB,
}

#[derive(strum::EnumIter, Debug, Clone, Copy, PartialEq)]
enum CardField {
    Name,
    Birthday,
    Medicine,
    Bloodtype,
    Allergies,
    Id,
    Country,
}

impl CardField {
    fn question_from_other(&self, other: &Card, other_field: CardField) -> String {
        let start = match self {
            CardField::Name => "Wie heißt die Person",
            CardField::Birthday => "Wann hat die Person Geburtstag",
            CardField::Medicine => "Nimmt die Person Medikamente",
            CardField::Bloodtype => "Welche Blutgruppe hat die Person",
            CardField::Allergies => "Welche Allergien hat die Person",
            CardField::Id => "Wie lautet die Nummer der Person",
            CardField::Country => "Aus welchem Land kommt die Person",
        };
        let end = match other_field {
            CardField::Name => format!(", die {} heißt?", other.name),
            CardField::Birthday => {
                format!(
                    ", die am {}. {} Geburtstag hat?",
                    other.birthday.0, other.birthday.1
                )
            }
            CardField::Medicine if other.medicine => ", die Medikamente nimmt?".to_string(),
            CardField::Medicine => ", die keine Medikamente nimmt?".to_string(),
            CardField::Bloodtype => format!(", die Blutgruppe {} hat?", other.bloodtype),
            CardField::Allergies if other.allergies.is_empty() => {
                ", die keine Allergien hat?".to_string()
            }
            CardField::Allergies => {
                format!(", die gegen {} allergisch ist?", other.allergies.join(", "))
            }
            CardField::Id => format!(", deren Nummer {} lautet?", other.id_string()),
            CardField::Country => format!(", die aus {} kommt?", other.country),
        };
        format!("{start}{end}")
    }
}

#[derive(strum::EnumIter, strum::Display, Debug, Clone, Copy, PartialEq)]
pub enum BloodType {
    A,
    B,
    AB,
    Null,
}

/// Generates a pronounceable two-syllable name with 6 letters (CVC + CVC, e.g. "BALDER").
fn two_syllable_name(rng: &mut fastrand::Rng) -> String {
    const CONSONANTS: &[u8] = b"BDFGHKLMNPRSTVWZ";
    const VOWELS: &[u8] = b"AEIOU";
    [
        CONSONANTS, VOWELS, CONSONANTS, CONSONANTS, VOWELS, CONSONANTS,
    ]
    .iter()
    .map(|set| *rng.choice(*set).unwrap() as char)
    .collect()
}

const MONTHS: &[&str] = &[
    "Jänner",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

const COUNTRIES: &[&str] = &[
    "Afghanistan",
    "Ägypten",
    "Albanien",
    "Algerien",
    "Andorra",
    "Angola",
    "Antigua und Barbuda",
    "Äquatorialguinea",
    "Argentinien",
    "Armenien",
    "Aserbaidschan",
    "Äthiopien",
    "Australien",
    "Bahamas",
    "Bahrain",
    "Bangladesch",
    "Barbados",
    "Belarus",
    "Belgien",
    "Belize",
    "Benin",
    "Bhutan",
    "Bolivien",
    "Bosnien und Herzegowina",
    "Botsuana",
    "Brasilien",
    "Brunei Darussalam",
    "Bulgarien",
    "Burkina Faso",
    "Burundi",
    "Cabo Verde",
    "Chile",
    "China",
    "Cookinseln",
    "Costa Rica",
    "Côte d'Ivoire",
    "Dänemark",
    "Deutschland",
    "Dominica",
    "Dominikanische Republik",
    "Dschibuti",
    "Ecuador",
    "El Salvador",
    "Eritrea",
    "Estland",
    "Eswatini",
    "Fidschi",
    "Finnland",
    "Frankreich",
    "Gabun",
    "Gambia",
    "Georgien",
    "Ghana",
    "Grenada",
    "Griechenland",
    "Guatemala",
    "Guinea",
    "Guinea-Bissau",
    "Guyana",
    "Haiti",
    "Heiliger Stuhl",
    "Honduras",
    "Indien",
    "Indonesien",
    "Irak",
    "Iran",
    "Irland",
    "Island",
    "Israel",
    "Italien",
    "Jamaika",
    "Japan",
    "Jemen",
    "Jordanien",
    "Kambodscha",
    "Kamerun",
    "Kanada",
    "Kasachstan",
    "Katar",
    "Kenia",
    "Kirgisistan",
    "Kiribati",
    "Kolumbien",
    "Komoren",
    "Kongo",
    "Korea",
    "Kosovo",
    "Kroatien",
    "Kuba",
    "Kuwait",
    "Laos",
    "Lesotho",
    "Lettland",
    "Libanon",
    "Liberia",
    "Libyen",
    "Liechtenstein",
    "Litauen",
    "Luxemburg",
    "Madagaskar",
    "Malawi",
    "Malaysia",
    "Malediven",
    "Mali",
    "Malta",
    "Marokko",
    "Marshallinseln",
    "Mauretanien",
    "Mauritius",
    "Mexiko",
    "Mikronesien",
    "Moldau",
    "Monaco",
    "Mongolei",
    "Montenegro",
    "Mosambik",
    "Myanmar",
    "Namibia",
    "Naoero",
    "Nepal",
    "Neuseeland",
    "Nicaragua",
    "Niederlande",
    "Niger",
    "Nigeria",
    "Niue",
    "Nordmazedonien",
    "Norwegen",
    "Oman",
    "Österreich",
    "Pakistan",
    "Palau",
    "Panama",
    "Papua-Neuguinea",
    "Paraguay",
    "Peru",
    "Philippinen",
    "Polen",
    "Portugal",
    "Ruanda",
    "Rumänien",
    "Russische Föderation",
    "Salomonen",
    "Sambia",
    "Samoa",
    "San Marino",
    "São Tomé und Príncipe",
    "Saudi-Arabien",
    "Schweden",
    "Schweiz",
    "Senegal",
    "Serbien ",
    "Seychellen",
    "Sierra Leone",
    "Simbabwe",
    "Singapur",
    "Slowakei",
    "Slowenien",
    "Somalia",
    "Spanien",
    "Sri Lanka",
    "St. Kitts und Nevis",
    "St. Lucia",
    "St. Vincent und die Grenadinen",
    "Südafrika",
    "Sudan",
    "Südsudan",
    "Suriname",
    "Syrien",
    "Tadschikistan",
    "Tansania",
    "Thailand",
    "Timor-Leste",
    "Togo",
    "Tonga",
    "Trinidad und Tobago",
    "Tschad",
    "Tschechien",
    "Tunesien",
    "Türkei",
    "Turkmenistan",
    "Tuvalu",
    "Uganda",
    "Ukraine",
    "Ungarn",
    "Uruguay",
    "Usbekistan",
    "Vanuatu",
    "Vatikanstadt",
    "Venezuela",
    "Vereinigte Arabische Emirate",
    "Vereinigte Staaten",
    "Vereinigtes Königreich",
    "Vietnam",
    "Zentralafrikanische Republik",
    "Zypern",
];

const ALLERGIES: &[&str] = &[
    "Chinin",
    "Ingwer",
    "Knoblauch",
    "Eiweiß",
    "Bananen",
    "Gräserpollen",
    "Hausstaub",
    "Käse",
    "Neurodermitis",
    "Tee",
    "Kürbis",
    "Propylenglycol",
    "Zwiebel",
    "Nickel",
    "Nikotin",
    "Reinigungsmittel",
    "Kohl",
    "Wolle",
    "Handy",
    "Birke",
    "Hühnereier",
    "Katzen",
    "Löwenzahn",
    "Marzipan",
    "Erdnüsse",
    "Walnüsse",
    "Apfel",
    "Platanen",
    "Katzenhaare",
    "Mandeln",
    "Rindfleisch",
    "Sesam",
    "Esche",
    "Pfefferminze",
    "Fenchel",
    "Tomaten",
    "Paprika",
    "Bienen",
    "Soja",
    "Erdbeeren",
    "Wespen",
    "Kaffee",
    "Laktose",
    "Weizen",
    "Roggen",
    "Oliven",
    "Sonne",
    "Penicillin",
    "Schokolade",
    "Nüsse",
    "Trauben",
    "Kakao",
    "Eukalyptus",
    "Fisch",
    "Hefe",
    "Krustentiere",
    "Papel",
    "Zimt",
    "Gluten",
    "Pflaumen",
    "Kräuter",
    "Vanille",
    "Kartoffeln",
    "Lupine",
    "Senf",
    "Chrom",
    "Kapern",
    "Zink",
    "Mehl",
];
