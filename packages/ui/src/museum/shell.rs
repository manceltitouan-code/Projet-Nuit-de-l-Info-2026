//! Shared museum application shell (top bar, content slot, footer, and full map modal).

use std::borrow::Cow;

use api::{catalog, WingKind};
use dioxus::prelude::*;

use super::assets::{
    ICON_AUDIO, ICON_BACK, ICON_BACK_MUTED, ICON_CLOSE, ICON_EMBLEM, ICON_MAP, MUSEUM_CSS,
};

#[component]
pub fn MuseumShell(
    can_go_back: bool,
    breadcrumb: Cow<'static, str>,
    current_exhibit_id: Option<&'static str>,
    mut map_open: Signal<bool>,
    mut audio_enabled: Signal<bool>,
    on_back: EventHandler<()>,
    on_home: EventHandler<()>,
    on_select_exhibit: EventHandler<&'static str>,
    children: Element,
) -> Element {
    let cat = catalog();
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
    let audio_class = if audio_enabled() {
        "topbar-btn topbar-btn--active"
    } else {
        "topbar-btn topbar-btn--muted"
    };

    rsx! {
        document::Stylesheet { href: MUSEUM_CSS }

        div { class: "museum-viewport",
            div { class: "museum-shell",
                // Top Bar ("Barre du jeu")
                header { class: "museum-topbar",
                    button {
                        r#type: "button",
                        class: back_class,
                        disabled: !can_go_back,
                        aria_label: "Retour",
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
                        span { "Retour" }
                    }

                    button {
                        r#type: "button",
                        class: "topbar-identity",
                        aria_label: "Retourner au Hall d'entrée du musée",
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
                            class: map_class,
                            aria_label: "Plan du musée",
                            aria_expanded: "{map_open()}",
                            onclick: move |_| map_open.toggle(),
                            img {
                                src: ICON_MAP,
                                alt: "",
                                class: "topbar-btn__icon",
                                width: "15",
                                height: "15",
                            }
                        }
                        button {
                            r#type: "button",
                            class: audio_class,
                            aria_label: if audio_enabled() {
                                "Désactiver l'audioguide"
                            } else {
                                "Activer l'audioguide"
                            },
                            aria_pressed: "{audio_enabled()}",
                            onclick: move |_| audio_enabled.toggle(),
                            img {
                                src: ICON_AUDIO,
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
                        aria_label: "Plan du musée",
                        onclick: move |_| map_open.set(false),
                        div {
                            class: "map-modal",
                            onclick: move |evt| evt.stop_propagation(),
                            div { class: "map-modal__header",
                                h2 { class: "map-modal__title", "Plan du musée · Navigation rapide" }
                                button {
                                    r#type: "button",
                                    class: "robert-bar__close",
                                    aria_label: "Fermer le plan",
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
                                span { "01 · Hall d’entrée" }
                                span { class: "map-modal__item-meta", "ACCUEIL" }
                            }

                            div { class: "map-modal__columns",
                                div { class: "map-modal__wing",
                                    h3 { class: "map-modal__wing-title", "01 · Exposition Permanente" }
                                    for exhibit in cat.exhibits_in_wing(WingKind::Permanent) {
                                        button {
                                            key: "{exhibit.id}",
                                            r#type: "button",
                                            class: if current_exhibit_id == Some(&*exhibit.id) {
                                                "map-modal__item map-modal__item--current"
                                            } else {
                                                "map-modal__item"
                                            },
                                            onclick: move |_| {
                                                map_open.set(false);
                                                on_select_exhibit.call(&*exhibit.id);
                                            },
                                            span { "Pièce {exhibit.room_number} · {exhibit.title}" }
                                            span { class: "map-modal__item-meta",
                                                if exhibit.is_prospective() {
                                                    "{exhibit.year} · FICTION"
                                                } else {
                                                    "{exhibit.year}"
                                                }
                                            }
                                        }
                                    }
                                }

                                div { class: "map-modal__wing",
                                    h3 { class: "map-modal__wing-title map-modal__wing-title--temp",
                                        "02 · Exposition Temporaire"
                                    }
                                    for exhibit in cat.exhibits_in_wing(WingKind::Temporary) {
                                        button {
                                            key: "{exhibit.id}",
                                            r#type: "button",
                                            class: if current_exhibit_id == Some(&*exhibit.id) {
                                                "map-modal__item map-modal__item--current"
                                            } else {
                                                "map-modal__item"
                                            },
                                            onclick: move |_| {
                                                map_open.set(false);
                                                on_select_exhibit.call(&*exhibit.id);
                                            },
                                            span { "Pièce {exhibit.room_number} · {exhibit.title}" }
                                            span { class: "map-modal__item-meta",
                                                if exhibit.is_prospective() {
                                                    "{exhibit.year} · FICTION"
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
            }
        }
    }
}
