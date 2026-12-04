//! Offline family quiz modal: questions come from the static catalog, scores are
//! queued in the browser and synced to the server when the network is back.

use crate::lang::use_lang;
use crate::museum::assets::ICON_CLOSE;
use crate::tunnel::use_tunnel;
use api::quiz::{question, Kind, Question, QUESTIONS_PER_GAME};
use api::{catalog_for, MuseumCatalog, Ui};
use dioxus::prelude::*;

fn choice_label(
    q: &Question,
    i: usize,
    ui: &'static Ui,
    cat: &MuseumCatalog,
    other: &MuseumCatalog,
) -> String {
    let c = q.choices.get(i).copied().unwrap_or(0);
    match q.kind {
        Kind::Year => cat.exhibits.get(c).map_or(0, |e| e.year).to_string(),
        Kind::Era => (if c == 0 {
            ui.quiz_real
        } else {
            ui.quiz_fiction
        })
        .to_string(),
        Kind::Title => other.exhibits.get(c).map_or("", |e| e.title).to_owned(),
    }
}

#[component]
pub(crate) fn QuizModal() -> Element {
    let lang = use_lang();
    let ui = lang().ui();
    let cat = catalog_for(lang());
    let other = catalog_for(lang().other());
    let mut tunnel = use_tunnel();

    let mut seed = use_signal(|| None::<u64>);
    let mut step = use_signal(|| 0_usize);
    let mut score = use_signal(|| 0_usize);
    let mut picked = use_signal(|| None::<usize>);
    let mut outcome = use_signal(|| None::<[u32; 2]>);

    use_effect(move || {
        spawn(async move {
            let mut ev = document::eval("dioxus.send(Date.now());");
            if let Ok(now) = ev.recv::<u64>().await {
                seed.set(Some(now));
            }
        });
    });

    let finished = step() >= QUESTIONS_PER_GAME;
    let current = seed().and_then(|s| question(cat, s, step()));
    let answer = current.map(|q| q.answer);
    let shown = (step() + 1).min(QUESTIONS_PER_GAME);
    let is_last = step() + 1 >= QUESTIONS_PER_GAME;
    let subject = current
        .and_then(|q| cat.exhibits.get(q.exhibit))
        .map_or("", |e| e.title);
    let prompt = current.map_or("", |q| match q.kind {
        Kind::Year => ui.quiz_q_year,
        Kind::Era => ui.quiz_q_era,
        Kind::Title => ui.quiz_q_title,
    });

    let choices: Vec<(usize, String, &'static str)> = current.map_or_else(Vec::new, |q| {
        (0..q.count)
            .map(|i| {
                let label = choice_label(&q, i, ui, cat, other);
                let (mark, class) = match picked() {
                    Some(_) if i == q.answer => ("✓ ", "quiz-choice quiz-choice--right"),
                    Some(p) if p == i => ("✗ ", "quiz-choice quiz-choice--wrong"),
                    Some(_) => ("", "quiz-choice quiz-choice--dim"),
                    None => ("", "quiz-choice"),
                };
                (i, format!("{mark}{label}"), class)
            })
            .collect()
    });

    rsx! {
        div {
            class: "quiz-backdrop",
            role: "dialog",
            aria_modal: "true",
            aria_label: ui.quiz_title,
            onclick: move |_| tunnel.family_open.set(false),
            div {
                class: "quiz-card",
                onclick: move |evt| evt.stop_propagation(),
                div { class: "quiz-head",
                    h2 { class: "quiz-title", "{ui.quiz_title}" }
                    button {
                        r#type: "button",
                        class: "robert-bar__close",
                        aria_label: ui.quiz_close_aria,
                        onclick: move |_| tunnel.family_open.set(false),
                        img {
                            src: ICON_CLOSE,
                            alt: "",
                            class: "btn-icon-13",
                            width: "13",
                            height: "13",
                        }
                    }
                }

                if finished {
                    div { class: "quiz-result",
                        p { class: "quiz-score", "{ui.quiz_score} : {score()} / {QUESTIONS_PER_GAME}" }
                        if let Some([pending, best]) = outcome() {
                            p { class: "quiz-prompt", "{ui.quiz_best} : {best} / {QUESTIONS_PER_GAME}" }
                            p {
                                class: if pending == 0 { "quiz-sync quiz-sync--ok" } else { "quiz-sync" },
                                role: "status",
                                if pending == 0 { "{ui.quiz_synced}" } else { "{ui.quiz_pending}" }
                            }
                        }
                        div { class: "quiz-actions",
                            button {
                                r#type: "button",
                                class: "btn-primary",
                                onclick: move |_| {
                                    seed.set(seed().map(|s| s.wrapping_add(1)));
                                    step.set(0);
                                    score.set(0);
                                    picked.set(None);
                                    outcome.set(None);
                                },
                                "{ui.quiz_replay}"
                            }
                            button {
                                r#type: "button",
                                class: "btn-secondary",
                                onclick: move |_| tunnel.family_open.set(false),
                                "{ui.quiz_close}"
                            }
                        }
                    }
                } else if current.is_some() {
                    p { class: "quiz-progress", "{ui.quiz_progress} {shown} / {QUESTIONS_PER_GAME}" }
                    p { class: "quiz-prompt", "{prompt}" }
                    p { class: "quiz-subject", "{subject}" }
                    div { class: "quiz-choices",
                        for (i, text, class) in choices {
                            button {
                                key: "{i}",
                                r#type: "button",
                                class,
                                disabled: picked().is_some(),
                                onclick: move |_| {
                                    if picked().is_none() {
                                        picked.set(Some(i));
                                        if Some(i) == answer {
                                            score.set(score() + 1);
                                        }
                                    }
                                },
                                "{text}"
                            }
                        }
                    }
                    if let Some(p) = picked() {
                        p { class: "quiz-feedback", role: "status",
                            if Some(p) == answer { "{ui.quiz_correct}" } else { "{ui.quiz_wrong}" }
                        }
                        div { class: "quiz-actions",
                            button {
                                r#type: "button",
                                class: "btn-primary",
                                onclick: move |_| {
                                    let next = step() + 1;
                                    picked.set(None);
                                    step.set(next);
                                    if next >= QUESTIONS_PER_GAME {
                                        let final_score = score();
                                        spawn(async move {
                                            let mut ev = document::eval(&format!(
                                                "if (typeof window.ndiQueue === 'function') {{ window.ndiQueue({final_score}).then(r => dioxus.send(r)); }} else {{ dioxus.send([1, {final_score}]); }}"
                                            ));
                                            if let Ok(res) = ev.recv::<[u32; 2]>().await {
                                                outcome.set(Some(res));
                                            }
                                        });
                                    }
                                },
                                if is_last { "{ui.quiz_finish}" } else { "{ui.quiz_next}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
