use itertools::Itertools;

use crate::word_list;

#[derive(Debug, Clone)]
pub struct GameSet(pub Vec<Word>);

impl GameSet {
    pub fn new() -> Self {
        let mut set: Vec<&'static str> = Vec::new();
        for list in word_list::WORDS {
            set.extend(fastrand::choose_multiple(list.iter().copied(), 4));
        }
        fastrand::shuffle(&mut set);
        set.truncate(15);
        Self(set.into_iter().map(Word::new).collect())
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
    fn new(word: &'static str) -> Self {
        Self {
            word,
            question: Self::question(word),
            answers: Self::answers(word),
            solution: word.chars().next().unwrap(),
        }
    }

    fn question(word: &str) -> String {
        let mut chars: Vec<_> = word.to_uppercase().chars().collect();
        fastrand::shuffle(&mut chars);
        chars.into_iter().collect()
    }

    fn answers(word: &str) -> [char; 4] {
        let mut answers = [' '; 4];
        let mut chars = word.chars().map(|a| a.to_ascii_uppercase());

        answers[0] = chars.next().unwrap();
        let rest = fastrand::choose_multiple(chars.unique(), 3);
        answers[1..].copy_from_slice(&rest);
        fastrand::shuffle(&mut answers);

        answers
    }
}
