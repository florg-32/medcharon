use strum::IntoEnumIterator;

use crate::remember::{Card, CardField, Draft};

/// "Welche Blutgruppe hat die Person, die aus Kroatien kommt?"
pub fn a_from_b(cards: &[Card], rng: &mut fastrand::Rng) -> Option<Draft> {
    lookup(
        CardField::random_text(rng),
        CardField::random_text(rng),
        cards,
        rng,
    )
}

/// Like [`a_from_b`], but the person is shown as a picture
pub fn a_from_image(cards: &[Card], rng: &mut fastrand::Rng) -> Option<Draft> {
    lookup(CardField::random_text(rng), CardField::Image, cards, rng)
}

/// Like [`a_from_b`], but the answers are pictures
pub fn image_from_a(cards: &[Card], rng: &mut fastrand::Rng) -> Option<Draft> {
    lookup(CardField::Image, CardField::random_text(rng), cards, rng)
}

/// Asks for `asked` of the only person with their value of `known`
fn lookup(
    asked: CardField,
    known: CardField,
    cards: &[Card],
    rng: &mut fastrand::Rng,
) -> Option<Draft> {
    let card = rng.choice(cards).unwrap();
    if asked == known
        || cards
            .iter()
            .filter(|c| c.field(known) == card.field(known))
            .count()
            > 1
    {
        return None;
    }
    Some(Draft {
        text: asked.question_about(card, &[known]),
        card: card.clone(),
        asked,
        show_image: known == CardField::Image,
    })
}

/// "Wie heißt die Person, die Medikamente nimmt und die Blutgruppe B hat?"
pub fn two_criteria(cards: &[Card], rng: &mut fastrand::Rng) -> Option<Draft> {
    let card = rng.choice(cards).unwrap();
    let matches =
        |c: &Card, fields: &[CardField]| fields.iter().all(|&f| c.field(f) == card.field(f));
    // Neither criterion may identify the person on its own
    let shared = CardField::iter().filter(|&f| {
        f != CardField::Image && cards.iter().filter(|c| matches(c, &[f])).count() > 1
    });
    let known = rng.choose_multiple(shared, 2);
    let asked = CardField::random_text(rng);
    if known.len() < 2
        || known.contains(&asked)
        || cards.iter().filter(|c| matches(c, &known)).count() > 1
    {
        return None;
    }
    Some(Draft {
        text: asked.question_about(card, &known),
        card: card.clone(),
        asked,
        show_image: false,
    })
}

/// "Wie heißt die Person, deren Nummer mit 9 endet?"
pub fn id_digits(cards: &[Card], rng: &mut fastrand::Rng) -> Option<Draft> {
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
    Some(Draft {
        text: format!("Wie heißt die Person, deren Nummer mit {part} {verb}?"),
        card: card.clone(),
        asked: CardField::Name,
        show_image: false,
    })
}

/// "Wie heißt die Person, die als einzige gegen Nüsse allergisch ist?"
pub fn single_allergy(cards: &[Card], rng: &mut fastrand::Rng) -> Option<Draft> {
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
    Some(Draft {
        text: format!("Wie heißt die Person, die als einzige gegen {allergy} allergisch ist?"),
        card: card.clone(),
        asked: CardField::Name,
        show_image: false,
    })
}
