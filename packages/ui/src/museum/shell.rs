//! Shared museum application shell (top bar, content slot, footer, and full map modal).

use std::borrow::Cow;

use crate::lang::{set_lang, use_lang};
use crate::quiz::QuizModal;
use crate::tunnel::{toggle_crossing, use_tunnel, StatusRegion};
use api::{catalog_for, WingKind};
use dioxus::prelude::*;

use super::assets::{ICON_BACK, ICON_BACK_MUTED, ICON_CLOSE, ICON_EMBLEM, ICON_MAP, MUSEUM_CSS};

#[component]
pub fn MuseumShell(
    can_go_back: bool,
    breadcrumb: Cow<'static, str>,
    current_exhibit_id: Option<&'static str>,
    mut map_open: Signal<bool>,
    on_back: EventHandler<()>,
    on_home: EventHandler<()>,
    on_select_exhibit: EventHandler<&'static str>,
    children: Element,
) -> Element {
    let lang = use_lang();
    let ui = lang().ui();
    let cat = catalog_for(lang());
    let mut tunnel = use_tunnel();
    let crossing_on = (tunnel.crossing)();
    let quiz_unlocked = (tunnel.quiz_unlocked)();
    let quiz_open = (tunnel.family_open)() && quiz_unlocked;
    use_effect(move || {
        if (tunnel.family_open)() && (tunnel.quiz_unlocked)() && *map_open.peek() {
            map_open.set(false);
        }
    });
    let viewport_class = if (tunnel.swell)() {
        "museum-viewport museum-viewport--swell"
    } else {
        "museum-viewport"
    };
    let theme = if (tunnel.dark)() { "tunnel" } else { "day" };
    let back_icon = if can_go_back {
        ICON_BACK
    } else {
        ICON_BACK_MUTED
    };
    let back_class = if can_go_back {
        "topbar-btn"
    } else {
        "topbar-btn topbar-btn--muted"
    };
    let map_class = if map_open() {
        "topbar-btn topbar-btn--active"
    } else {
        "topbar-btn"
    };

    rsx! {
        document::Stylesheet { href: MUSEUM_CSS }

        div { class: viewport_class, "data-theme": theme,
            div { class: "museum-shell",
                StatusRegion {}
                // Top Bar ("Barre du jeu")
                header { class: "museum-topbar",
                    button {
                        r#type: "button",
                        class: back_class,
                        disabled: !can_go_back,
                        aria_label: "{ui.back}",
                        onclick: move |_| {
                            if can_go_back {
                                on_back.call(());
                            }
                        },
                        img {
                            src: back_icon,
                            alt: "",
                            class: "topbar-btn__icon",
                            width: "15",
                            height: "15",
                        }
                        span { "{ui.back}" }
                    }

                    button {
                        r#type: "button",
                        class: "topbar-identity",
                        aria_label: "{ui.home_aria}",
                        onclick: move |_| on_home.call(()),
                        img {
                            src: ICON_EMBLEM,
                            alt: "",
                            class: "topbar-identity__emblem",
                            width: "18",
                            height: "18",
                        }
                        h1 { class: "topbar-identity__title", "{cat.museum_name}" }
                    }

                    div { class: "topbar-controls",
                        button {
                            r#type: "button",
                            class: if quiz_open { "topbar-btn topbar-btn--active" } else { "topbar-btn" },
                            disabled: !quiz_unlocked,
                            aria_pressed: "{quiz_open}",
                            title: if quiz_unlocked { ui.quiz_button } else { ui.quiz_locked },
                            onclick: move |_| {
                                if quiz_unlocked {
                                    map_open.set(false);
                                    tunnel.family_open.set(true);
                                }
                            },
                            if quiz_open {
                                span { class: "topbar-btn__check", aria_hidden: "true", "✓" }
                            }
                            span { "{ui.quiz_button}" }
                        }
                        button {
                            r#type: "button",
                            class: if crossing_on { "topbar-btn topbar-btn--active" } else { "topbar-btn" },
                            aria_label: ui.crossing_aria,
                            aria_pressed: "{crossing_on}",
                            onclick: move |_| toggle_crossing(tunnel, lang),
                            if crossing_on {
                                span { class: "topbar-btn__check", aria_hidden: "true", "✓" }
                            }
                            span { if crossing_on { "{ui.crossing_stop}" } else { "{ui.crossing_start}" } }
                        }
                        button {
                            r#type: "button",
                            class: "topbar-btn",
                            aria_label: ui.lang_switch_aria,
                            onclick: move |_| set_lang(lang, lang().other()),
                            span { "{ui.lang_switch_label}" }
                        }
                        button {
                            r#type: "button",
                            class: map_class,
                            aria_label: "{ui.map_aria}",
                            aria_expanded: "{map_open()}",
                            onclick: move |_| {
                                let next = !map_open();
                                if next {
                                    tunnel.family_open.set(false);
                                }
                                map_open.set(next);
                            },
                            img {
                                src: ICON_MAP,
                                alt: "",
                                class: "topbar-btn__icon",
                                width: "15",
                                height: "15",
                            }
                        }
                    }
                }

                // Active screen content (Hall or Exhibit Room)
                main { {children} }

                // Footer Bar ("Repères de l'aventure")
                footer { class: "museum-footer",
                    p { "{breadcrumb}" }
                    p { "{cat.period_label}" }
                }

                // Interactive Full Museum Map Modal
                if map_open() {
                    div {
                        class: "map-modal-backdrop",
                        role: "dialog",
                        aria_modal: "true",
                        aria_label: "{ui.map_aria}",
                        onclick: move |_| map_open.set(false),
                        div {
                            class: "map-modal",
                            onclick: move |evt| evt.stop_propagation(),
                            div { class: "map-modal__header",
                                h2 { class: "map-modal__title", "{ui.map_title}" }
                                button {
                                    r#type: "button",
                                    class: "robert-bar__close",
                                    aria_label: "{ui.map_close_aria}",
                                    onclick: move |_| map_open.set(false),
                                    img {
                                        src: ICON_CLOSE,
                                        alt: "",
                                        class: "btn-icon-13",
                                        width: "13",
                                        height: "13",
                                    }
                                }
                            }

                            button {
                                r#type: "button",
                                class: if current_exhibit_id.is_none() {
                                    "map-modal__item map-modal__item--current"
                                } else {
                                    "map-modal__item"
                                },
                                onclick: move |_| {
                                    map_open.set(false);
                                    on_home.call(());
                                },
                                span { "{ui.map_hall_item}" }
                                span { class: "map-modal__item-meta", "{ui.map_hall_meta}" }
                            }

                            div { class: "map-modal__columns",
                                div { class: "map-modal__wing",
                                    h3 { class: "map-modal__wing-title", "{ui.map_permanent_title}" }
                                    for exhibit in cat.exhibits_in_wing(WingKind::Permanent) {
                                        button {
                                            key: "{exhibit.id}",
                                            r#type: "button",
                                            class: if current_exhibit_id == Some(exhibit.id) {
                                                "map-modal__item map-modal__item--current"
                                            } else {
                                                "map-modal__item"
                                            },
                                            onclick: move |_| {
                                                map_open.set(false);
                                                on_select_exhibit.call(exhibit.id);
                                            },
                                            span { "{ui.room_word} {exhibit.room_number} · {exhibit.title}" }
                                            span { class: "map-modal__item-meta",
                                                if exhibit.is_prospective() {
                                                    "{exhibit.year} · {ui.fiction}"
                                                } else {
                                                    "{exhibit.year}"
                                                }
                                            }
                                        }
                                    }
                                }

                                div { class: "map-modal__wing",
                                    h3 { class: "map-modal__wing-title map-modal__wing-title--temp",
                                        "{ui.map_temporary_title}"
                                    }
                                    for exhibit in cat.exhibits_in_wing(WingKind::Temporary) {
                                        button {
                                            key: "{exhibit.id}",
                                            r#type: "button",
                                            class: if current_exhibit_id == Some(exhibit.id) {
                                                "map-modal__item map-modal__item--current"
                                            } else {
                                                "map-modal__item"
                                            },
                                            onclick: move |_| {
                                                map_open.set(false);
                                                on_select_exhibit.call(exhibit.id);
                                            },
                                            span { "{ui.room_word} {exhibit.room_number} · {exhibit.title}" }
                                            span { class: "map-modal__item-meta",
                                                if exhibit.is_prospective() {
                                                    "{exhibit.year} · {ui.fiction}"
                                                } else {
                                                    "{exhibit.year}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                if quiz_open {
                    QuizModal {}
                }
            }
        }
    }
}
