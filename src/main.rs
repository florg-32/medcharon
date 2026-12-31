use std::time::Duration;

use dioxus::prelude::*;
use dioxus_timers::use_interval;

mod remember;
mod word_list;
mod words;

const PICO_CSS: Asset = asset!("/assets/pico.min.css");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::LaunchBuilder::new().launch(|| {
        rsx! {
            Router::<Route> {}
        }
    });
}

#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home,
    #[route("/words")]
    Words,
    #[route("/words/:seed", Words)]
    SeededWords { seed: u64 },
    #[route("/remember")]
    Remember,
    #[route("/remember/:seed", Remember)]
    SeededRemember { seed: u64 },
}

#[component]
fn Shell() -> Element {
    rsx! {
        document::Stylesheet { href: PICO_CSS }
        document::Stylesheet { href: MAIN_CSS }
        main { class: "container", style: "margin-top: 2rem;", Outlet::<Route> {} }
    }
}

#[component]
fn Home() -> Element {
    rsx! {
        div { style: "min-height: calc(100vh - 4rem); display: flex; justify-content: center; align-items: center; flex-direction: column;",
            Link { to: Route::Words, "Unshuffle the letters" }
            Link { to: Route::Remember, "Brain the cards" }
        }
    }
}

#[component]
fn Words(seed: Option<u64>) -> Element {
    let mut rng = if let Some(s) = seed {
        fastrand::Rng::with_seed(s)
    } else {
        fastrand::Rng::new()
    };

    let set = use_hook(|| words::GameSet::new(&mut rng));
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
        div {
            class: "toolbar",
            style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 1rem;",
            h1 { style: "margin: 0;", "Wortflüssigkeit" }
            Timer { time: words::GAME_TIME }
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

#[component]
fn Remember(seed: Option<u64>) -> Element {
    let mut rng = if let Some(s) = seed {
        fastrand::Rng::with_seed(s)
    } else {
        fastrand::Rng::new()
    };

    let game = use_hook(|| remember::RememberGame::new(&mut rng));
    let mut state = use_signal(|| RememberPhase::Learning);
    let selections = use_hook(|| {
        (0..game.questions.len())
            .map(|_| Signal::new(None::<usize>))
            .collect::<Vec<_>>()
    });
    let mut reveal = use_signal(|| false);

    match *state.read() {
        RememberPhase::Learning => rsx! {
            div { class: "toolbar",
                h1 { "Merkfähigkeit" }
                Timer {
                    time: Duration::from_mins(8),
                    onexpire: move || state.set(RememberPhase::Wait),
                }
            }

            div { style: "display: grid; grid-template-columns: repeat(auto-fill, minmax(max(16rem, 40%), 1fr));",
                for card in game.cards.clone() {
                    {card.as_component()}
                }
            }
        },
        RememberPhase::Wait => {
            rsx! {
                div { class: "toolbar",
                    h1 { "Merkfähigkeit" }
                    Timer {
                        time: Duration::from_mins(40),
                        onexpire: move || state.set(RememberPhase::Questions),
                    }
                }
            }
        }
        RememberPhase::Questions => {
            // Only reads the selections while revealed, so this doesn't re-render on every click
            let score = reveal().then(|| {
                game.questions
                    .iter()
                    .zip(&selections)
                    .filter(|(q, s)| s() == Some(q.correct_index))
                    .count()
            });
            let total = game.questions.len();

            rsx! {
                div { class: "toolbar",
                    h1 { style: "margin: 0;", "Merkfähigkeit" }
                    Timer { time: Duration::from_mins(15) }
                    div { class: "group",
                        if let Some(score) = score {
                            span { class: "stat", "{score} / {total}" }
                        }
                        button { onclick: move |_| reveal.toggle(), "Lösung" }
                    }
                }
                div { style: "display: grid; gap: 1rem; margin-top: 1rem; grid-template-columns: repeat(auto-fill, minmax(max(16rem, 40%), 1fr));",
                    for (i, (question, selected)) in game.questions.iter().zip(selections.clone()).enumerate() {
                        {question.as_component(i + 1, selected, reveal())}
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum RememberPhase {
    Learning,
    Wait,
    Questions,
}

#[component]
fn Timer(time: Duration, #[props(default)] onexpire: EventHandler<()>) -> Element {
    let mut remaining_time = use_signal(|| time);
    let mut timer_active = use_signal(|| false);
    let _timer = use_interval(Duration::from_secs(1), move |_| {
        if timer_active() {
            let t = remaining_time().saturating_sub(Duration::from_secs(1));
            remaining_time.set(t);
        }
    });

    let time_up = remaining_time().is_zero();
    if time_up {
        onexpire(());
    }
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
            button {
                class: "outline",
                onclick: move |_| remaining_time.set(Duration::ZERO),
                "Skip"
            }
        }
    }
}

#[component]
fn WordComponent(
    index: usize,
    word: words::Word,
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
