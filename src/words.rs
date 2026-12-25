use crate::word_list;
use itertools::Itertools;
use std::time::Duration;

pub const GAME_TIME: Duration = Duration::from_mins(20);

#[derive(Debug, Clone)]
pub struct GameSet(pub Vec<Word>);

impl GameSet {
    pub fn new(rng: &mut fastrand::Rng) -> Self {
        let mut set: Vec<&'static str> = Vec::new();
        for list in word_list::WORDS {
            set.extend(rng.choose_multiple(list.iter().copied(), 4));
        }
        rng.shuffle(&mut set);
        set.truncate(15);
        Self(set.into_iter().map(|w| Word::new(w, rng)).collect())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub word: &'static str,
    pub question: String,
    pub answers: [char; 4],
    pub solution: char,
}

impl Word {
    fn new(word: &'static str, rng: &mut fastrand::Rng) -> Self {
        let mut chars: Vec<_> = word.to_uppercase().chars().collect();
        rng.shuffle(&mut chars);
        let question = chars.into_iter().collect();

        let mut answers = [' '; 4];
        let mut chars = word.chars().map(|a| a.to_ascii_uppercase()).unique();

        answers[0] = chars.next().unwrap();
        let rest = rng.choose_multiple(chars, 3);
        answers[1..(rest.len() + 1)].copy_from_slice(&rest);
        rng.shuffle(&mut answers);

        Self {
            word,
            question,
            answers,
            solution: word.chars().next().unwrap(),
        }
    }
}
