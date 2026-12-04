//! Entrance Hall view ("Hall du musée" — Figma node 2:2).

use api::{catalog, WingKind};
use dioxus::prelude::*;

use super::assets::{
    HALL_FRAME, HALL_INLAID_FLOOR, HALL_LEFT_BENCH, HALL_LEFT_DOOR, HALL_PILASTERS,
    HALL_RIGHT_DOOR, HALL_RIGHT_PLANTER, HALL_WALL_ACCENTS, ICON_CHAT, ICON_DOOR_ACTIVE,
    ICON_DOOR_IDLE, ICON_EXPLORE_DIAMOND, ICON_ROBERT_MASCOT,
};
use super::minimap::{MinimapLocation, MuseumMinimap};
use super::robert_bar::{RobertBar, RobertCtaKind};

#[component]
pub fn HallView(
    on_enter_wing: EventHandler<WingKind>,
    on_start_tour: EventHandler<()>,
    on_open_map: EventHandler<()>,
) -> Element {
    let cat = catalog();
    let hall = &cat.hall;
    let mut robert_open = use_signal(|| true);

    let permanent = cat.wing_info(WingKind::Permanent);
    let temporary = cat.wing_info(WingKind::Temporary);

    rsx! {
        // Interactive Vector Stage (1170 x 500 aspect ratio)
        section {
            class: "museum-stage",
            aria_label: "Hall d'entrée du musée",

            div { class: "stage-architecture", aria_hidden: "true",
                div { class: "stage-layer stage-layer--full",
                    img { src: HALL_FRAME, alt: "", decoding: "async" }
                }
                div { class: "stage-layer hall-left-door",
                    img { src: HALL_LEFT_DOOR, alt: "", decoding: "async" }
                }
                div { class: "stage-layer hall-right-door",
                    img { src: HALL_RIGHT_DOOR, alt: "", decoding: "async" }
                }
                div { class: "stage-layer hall-pilasters",
                    img { src: HALL_PILASTERS, alt: "", decoding: "async" }
                }
                div { class: "stage-layer hall-inlaid-floor",
                    div { class: "hall-inlaid-floor__inner",
                        img { src: HALL_INLAID_FLOOR, alt: "", decoding: "async" }
                    }
                }
                div { class: "stage-layer hall-left-bench",
                    img { src: HALL_LEFT_BENCH, alt: "", decoding: "async" }
                }
                div { class: "stage-layer hall-right-planter",
                    img { src: HALL_RIGHT_PLANTER, alt: "", decoding: "async" }
                }
                div { class: "stage-layer hall-wall-accents",
                    img { src: HALL_WALL_ACCENTS, alt: "", decoding: "async" }
                }
            }

            // Scene Badge (Top Left)
            div { class: "stage-badge stage-badge--left",
                span { class: "stage-badge__num", "{hall.scene_number}" }
                span { class: "stage-badge__label", "{hall.scene_title}" }
            }

            // Mode Badge (Top Right)
            div { class: "stage-badge stage-badge--right",
                img {
                    src: ICON_EXPLORE_DIAMOND,
                    alt: "",
                    class: "stage-badge__icon",
                    width: "10",
                    height: "10",
                }
                span { class: "stage-badge__mode", "EXPLORATION" }
            }

            // Portal Hotspot: Exposition Permanente
            button {
                r#type: "button",
                class: "stage-hotspot stage-hotspot--gold stage-hotspot--hall-left",
                aria_label: "Entrer dans l'Exposition Permanente",
                onclick: move |_| on_enter_wing.call(WingKind::Permanent),
                img { src: ICON_DOOR_ACTIVE, alt: "", width: "17", height: "17" }
            }

            // Portal Hotspot: Exposition Temporaire
            button {
                r#type: "button",
                class: "stage-hotspot stage-hotspot--hall-right",
                aria_label: "Entrer dans l'Exposition Temporaire",
                onclick: move |_| on_enter_wing.call(WingKind::Temporary),
                img { src: ICON_DOOR_IDLE, alt: "", width: "17", height: "17" }
            }

            // Door Plaque: Exposition Permanente
            if let Some(wing) = permanent {
                button {
                    r#type: "button",
                    class: "stage-door-btn stage-door-btn--primary stage-door-btn--left",
                    onclick: move |_| on_enter_wing.call(WingKind::Permanent),
                    span { class: "stage-door-btn__num", "{wing.number}" }
                    span { class: "stage-door-btn__text", "{wing.title}" }
                }
            }

            // Door Plaque: Exposition Temporaire
            if let Some(wing) = temporary {
                button {
                    r#type: "button",
                    class: "stage-door-btn stage-door-btn--right",
                    onclick: move |_| on_enter_wing.call(WingKind::Temporary),
                    span { class: "stage-door-btn__num stage-door-btn__num--temp", "{wing.number}" }
                    span { class: "stage-door-btn__text", "{wing.title}" }
                }
            }

            // Interactive Mascot Robert
            button {
                r#type: "button",
                class: "stage-robert stage-robert--hall",
                aria_label: "Parler à Robert ou lancer la visite guidée",
                onclick: move |_| {
                    if robert_open() {
                        on_start_tour.call(());
                    } else {
                        robert_open.set(true);
                    }
                },
                img {
                    src: ICON_ROBERT_MASCOT,
                    alt: "Robert, le guide du musée",
                    class: "stage-robert__avatar",
                    width: "64",
                    height: "64",
                }
                span { class: "stage-robert__pill",
                    img { src: ICON_CHAT, alt: "", width: "13", height: "13" }
                    span { "Robert" }
                }
            }
        }

        // Exploration Notebook ("Carnet d'exploration")
        div { class: "museum-notebook",
            div { class: "notebook-row",
                div { class: "wings-section",
                    p { class: "wings-heading", "{hall.wings_heading}" }
                    div { class: "wings-grid",
                        for wing in &cat.wings {
                            button {
                                key: "{wing.number}",
                                r#type: "button",
                                class: "wing-plaque",
                                onclick: move |_| on_enter_wing.call(wing.id),
                                div { class: "wing-plaque__head",
                                    span {
                                        class: if wing.id == WingKind::Temporary {
                                            "wing-plaque__num wing-plaque__num--temp"
                                        } else {
                                            "wing-plaque__num"
                                        },
                                        "{wing.number}"
                                    }
                                    p { class: "wing-plaque__title", "{wing.title}" }
                                }
                                p { class: "wing-plaque__desc", "{wing.description}" }
                            }
                        }
                    }
                }

                MuseumMinimap {
                    location: MinimapLocation::Hall,
                    location_label: hall.minimap_label,
                    on_open_map,
                }
            }

            if robert_open() {
                RobertBar {
                    role: hall.robert_role,
                    message: hall.robert_greeting,
                    cta_label: hall.robert_cta,
                    cta_kind: RobertCtaKind::GuidedTour,
                    on_cta: move |()| on_start_tour.call(()),
                    on_close: move |()| robert_open.set(false),
                }
            }
        }
    }
}
