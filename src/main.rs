use std::{ops::RangeInclusive, time::Duration};

use dioxus::prelude::*;
use dioxus_timers::use_interval;

const WORDS: &str = include_str!("../words.txt");
const TOTAL_TIME: Duration = Duration::from_mins(20);
const PICO_CSS: Asset = asset!("/assets/pico.min.css");
const MAIN_CSS: Asset = asset!("/assets/main.css");

const WORD_LENGTHS: RangeInclusive<usize> = 7..=10;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let set = use_hook(|| GameSet::new(&load_words()));
    let selections = use_hook(|| {
        (0..set.0.len())
            .map(|_| Signal::new(None::<char>))
            .collect::<Vec<_>>()
    });
    let mut reveal = use_signal(|| false);

    // Only reads the selections while revealed, so App doesn't re-render on every click
    let score = reveal().then(|| {
        set.0
            .iter()
            .zip(&selections)
            .filter(|(w, s)| s() == Some(w.solution))
            .count()
    });
    let total = set.0.len();

    rsx! {
        document::Stylesheet { href: PICO_CSS }
        document::Stylesheet { href: MAIN_CSS }
        main { class: "container", style: "margin-top: 2rem;",
            div {
                class: "toolbar",
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 1rem;",
                h1 { style: "margin: 0;", "Wortflüssigkeit" }
                Timer {}
                div { class: "group",
                    if let Some(score) = score {
                        span { class: "stat", "{score} / {total}" }
                    }
                    button { onclick: move |_| reveal.toggle(), "Lösung" }
                }
            }
            div { style: "display: grid; gap: 1rem; margin-top: 1rem; grid-template-columns: repeat(auto-fill, minmax(max(16rem, 30%), 1fr));",
                for (i, (word, selected_answer)) in set.0.into_iter().zip(selections.clone()).enumerate() {
                    WordComponent {
                        index: i + 1,
                        word,
                        reveal,
                        selected_answer,
                    }
                }
            }
        }
    }
}

#[component]
fn Timer() -> Element {
    let mut remaining_time = use_signal(|| TOTAL_TIME);
    let mut timer_active = use_signal(|| false);
    let _timer = use_interval(Duration::from_secs(1), move |_| {
        if timer_active() {
            let t = remaining_time().saturating_sub(Duration::from_secs(1));
            remaining_time.set(t);
        }
    });

    let time_up = remaining_time().is_zero();
    let secs = remaining_time().as_secs();

    rsx! {
        div { class: "group",
            span {
                class: "stat",
                style: if time_up { "color: var(--pico-del-color);" },
                "{secs / 60}:{secs % 60:02}"
            }
            button {
                class: "outline",
                disabled: time_up,
                onclick: move |_| timer_active.toggle(),
                if timer_active() {
                    "Pause"
                } else {
                    "Start"
                }
            }
        }
    }
}

/// Loads the word list, grouped by length: index `i` holds words of length `WORD_LENGTHS.start() + i`.
fn load_words() -> Vec<Vec<&'static str>> {
    let mut words = vec![Vec::new(); WORD_LENGTHS.count()];
    for word in WORDS.lines().map(str::trim) {
        let len = word.chars().count();
        if WORD_LENGTHS.contains(&len) {
            words[len - WORD_LENGTHS.start()].push(word);
        }
    }
    words
}

#[derive(Debug, Clone)]
struct GameSet(Vec<Word>);

impl GameSet {
    pub fn new(words: &[Vec<&'static str>]) -> Self {
        let mut set: Vec<&'static str> = Vec::new();
        for list in words {
            set.extend(fastrand::choose_multiple(list.iter().copied(), 4));
        }
        fastrand::shuffle(&mut set);
        set.truncate(15);
        Self(set.into_iter().map(Word::new).collect())
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Word {
    word: &'static str,
    question: String,
    answers: [char; 4],
    solution: char,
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
        let rest = fastrand::choose_multiple(chars, 3);
        answers[1..].copy_from_slice(&rest);
        fastrand::shuffle(&mut answers);

        answers
    }
}

#[component]
fn WordComponent(
    index: usize,
    word: Word,
    reveal: ReadSignal<bool>,
    selected_answer: Signal<Option<char>>,
) -> Element {
    let label = if reveal() { word.word } else { &word.question };
    let mut selected_answer = selected_answer;

    rsx! {
        article { style: "margin: 0;",
            header { style: "letter-spacing: 0.3rem; font-weight: bold;", "{index}. {label}" }
            fieldset { style: "display: flex; justify-content: space-around; margin: 0;",
                for answer in word.answers {
                    label {
                        input {
                            r#type: "radio",
                            name: "q{index}",
                            onchange: move |_| selected_answer.set(Some(answer)),
                            aria_invalid: reveal().then_some(*selected_answer.read() != Some(word.solution)),
                        }
                        "{answer}"
                    }
                }
            }
        }
    }
}
