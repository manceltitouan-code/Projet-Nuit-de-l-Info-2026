//! Modular Exhibit Room view ("Pièce 01 · James-Webb" — Figma node 2:8).
//!
//! Renders any `&'static Exhibit` from `packages/api/data/museum.json` with
//! pluggable vector scenes and artifacts.

use api::{catalog, Exhibit};
use dioxus::prelude::*;

use super::assets::{
    artifact_asset, ICON_CHAT, ICON_CLOSE, ICON_EXPLORE_DIAMOND, ICON_EYE, ICON_NEXT, ICON_PREV,
    ICON_ROBERT_MASCOT, JWST_PLATFORM, JWST_PRIMARY_MIRROR, JWST_SECONDARY_SUPPORT, JWST_SUNSHIELD,
    SPACE_CENTRAL_ALCOVE, SPACE_FRAME, SPACE_INLAID_FLOOR, SPACE_LEFT_NICHE, SPACE_LEFT_PILASTER,
    SPACE_ORRERY, SPACE_OUTER_TRIM, SPACE_PLINTH, SPACE_RIGHT_NICHE, SPACE_RIGHT_PILASTER,
};
use super::minimap::{MinimapLocation, MuseumMinimap};
use super::robert_bar::{RobertBar, RobertCtaKind};

#[component]
pub fn RoomView(
    exhibit: &'static Exhibit,
    guided_tour: bool,
    on_home: EventHandler<()>,
    on_select_exhibit: EventHandler<&'static str>,
    on_open_map: EventHandler<()>,
) -> Element {
    let cat = catalog();
    let (prev_id, next_id) = cat.neighbors(exhibit);
    let wing_label = cat
        .wing_info(exhibit.wing)
        .map_or("Galerie", |w| w.minimap_label);

    let mut inspect_open = use_signal(|| false);
    let mut robert_open = use_signal(|| true);
    let mut story_open = use_signal(|| false);

    // Reset transient overlays when switching rooms
    let current_id = exhibit.id;
    let mut last_id = use_signal(|| current_id);
    if last_id() != current_id {
        last_id.set(current_id);
        inspect_open.set(false);
        story_open.set(false);
        robert_open.set(true);
    }

    let robert_message = if story_open() {
        exhibit.robert_story
    } else {
        exhibit.robert_prompt
    };

    let story_label = if story_open() {
        "Fermer l'histoire"
    } else {
        "Lire l'histoire"
    };

    rsx! {
        // Interactive Room Stage (1170 x 500 aspect ratio)
        section {
            class: "museum-stage",
            aria_label: "{exhibit.gallery_name} — {exhibit.title}",

            // Modular Scene Background
            SceneBackdrop { scene_key: exhibit.scene_key }

            // Scene Badge (Top Left)
            div { class: "stage-badge stage-badge--left",
                span { class: "stage-badge__num", "{exhibit.scene_number}" }
                span { class: "stage-badge__label", "{exhibit.gallery_name}" }
            }

            // Mode Badge (Top Right)
            div {
                class: if guided_tour {
                    "stage-badge stage-badge--right stage-badge--tour"
                } else {
                    "stage-badge stage-badge--right"
                },
                img {e
                    src: ICON_EXPLORE_DIAMOND,
                    alt: "",
                    class: "stage-badge__icon",
                    width: "10",
                    height: "10",
                }
                span { class: "stage-badge__mode",
                    if guided_tour { "VISITE GUIDÉE" } else { "EXPLORATION" }
                }
            }

            // Modular Central Artifact Illustration
            ExhibitArtifact { exhibit }

            // Examine Hotspot (Eye icon)
            button {
                r#type: "button",
                class: "stage-hotspot stage-hotspot--gold stage-hotspot--room-eye",
                aria_label: "{exhibit.examine_label}",
                onclick: move |_| inspect_open.toggle(),
                img { src: ICON_EYE, alt: "", width: "17", height: "17" }
            }

            // Examine Plaque Button
            button {
                r#type: "button",
                class: "stage-door-btn stage-door-btn--primary stage-door-btn--center",
                onclick: move |_| inspect_open.toggle(),
                span { class: "stage-door-btn__num", "{exhibit.room_number}" }
                span { class: "stage-door-btn__text", "{exhibit.examine_label}" }
            }

            // Interactive Mascot Robert
            button {
                r#type: "button",
                class: "stage-robert stage-robert--room",
                aria_label: "Parler à Robert",
                onclick: move |_| {
                    robert_open.set(true);
                    story_open.toggle();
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

            // Exhibit Inspection Overlay
            if inspect_open() {
                div {
                    class: "inspect-overlay",
                    role: "dialog",
                    aria_modal: "true",
                    aria_label: "{exhibit.title}",
                    onclick: move |_| inspect_open.set(false),
                    div {
                        class: "inspect-card",
                        onclick: move |evt| evt.stop_propagation(),
                        div { class: "inspect-card__head",
                            div {
                                p { class: "inspect-card__eyebrow",
                                    "PIÈCE {exhibit.room_number}  ·  {exhibit.year}  ·  {exhibit.category}"
                                }
                                h2 { class: "inspect-card__title", "{exhibit.title}" }
                            }
                            button {
                                r#type: "button",
                                class: "robert-bar__close",
                                aria_label: "Fermer la fiche détaillée",
                                onclick: move |_| inspect_open.set(false),
                                img {
                                    src: ICON_CLOSE,
                                    alt: "",
                                    class: "btn-icon-13",
                                    width: "13",
                                    height: "13",
                                }
                            }
                        }

                        if exhibit.is_prospective() {
                            p { class: "inspect-card__prospective",
                                "Récit prospectif (2027 – 2046) : projection de fiction scientifique basée sur les recherches actuelles."
                            }
                        }

                        ul { class: "inspect-card__list",
                            for point in &exhibit.details {
                                li { "{point}" }
                            }
                        }
                    }
                }
            }
        }

        // Cartel & Visit Helper ("Cartel et aide à la visite")
        div { class: "museum-notebook",
            div { class: "notebook-row",
                article { class: "cartel",
                    div { class: "cartel__meta",
                        p { class: "cartel__eyebrow",
                            "PIÈCE {exhibit.room_number}  /  {exhibit.section_subtitle}"
                        }
                        div { class: "cartel__tags",
                            if exhibit.is_prospective() {
                                span { class: "era-pill", "PROSPECTIVE · FICTION" }
                            }
                            p { class: "cartel__year-cat",
                                "{exhibit.year}  ·  {exhibit.category}"
                            }
                        }
                    }

                    h2 { class: "cartel__title", "{exhibit.title}" }
                    p { class: "cartel__summary", "{exhibit.summary}" }

                    nav { class: "cartel__nav", aria_label: "Navigation entre les pièces",
                        button {
                            r#type: "button",
                            class: "btn-secondary",
                            onclick: move |_| match prev_id {
                                Some(id) => on_select_exhibit.call(id),
                                None => on_home.call(()),
                            },
                            img {
                                src: ICON_PREV,
                                alt: "",
                                class: "btn-icon-13",
                                width: "13",
                                height: "13",
                            }
                            span { "Précédent" }
                        }

                        button {
                            r#type: "button",
                            class: "btn-primary",
                            onclick: move |_| match next_id {
                                Some(id) => on_select_exhibit.call(id),
                                None => on_home.call(()),
                            },
                            span {
                                if next_id.is_some() { "Suivant" } else { "Hall" }
                            }
                            img {
                                src: ICON_NEXT,
                                alt: "",
                                class: "btn-icon-15",
                                width: "15",
                                height: "15",
                            }
                        }
                    }
                }

                MuseumMinimap {
                    location: MinimapLocation::Wing(exhibit.wing),
                    location_label: wing_label,
                    on_open_map,
                }
            }

            if robert_open() {
                RobertBar {
                    role: "ROBERT  /  GUIDE DU MUSÉE",
                    message: robert_message,
                    cta_label: story_label,
                    cta_kind: RobertCtaKind::Story,
                    on_cta: move |()| story_open.toggle(),
                    on_close: move |()| robert_open.set(false),
                }
            }
        }
    }
}

/// Renders the architectural backdrop matching `scene_key`.
/// New gallery backdrops can be registered here without touching `RoomView`.
#[component]
fn SceneBackdrop(scene_key: &'static str) -> Element {
    let _ = scene_key; // Future gallery backdrops can branch on `scene_key` here.
    rsx! {
        div { class: "stage-architecture", aria_hidden: "true",
            div { class: "stage-layer stage-layer--full",
                img { src: SPACE_FRAME, alt: "", decoding: "async" }
            }
            div { class: "stage-layer space-central-alcove",
                div { class: "space-central-alcove__inner",
                    img { src: SPACE_CENTRAL_ALCOVE, alt: "", decoding: "async" }
                }
            }
            div { class: "stage-layer space-orrery",
                img { src: SPACE_ORRERY, alt: "", decoding: "async" }
            }
            div { class: "stage-layer space-left-niche",
                div { class: "space-niche__inner",
                    img { src: SPACE_LEFT_NICHE, alt: "", decoding: "async" }
                }
            }
            div { class: "stage-layer space-right-niche",
                div { class: "space-niche__inner",
                    img { src: SPACE_RIGHT_NICHE, alt: "", decoding: "async" }
                }
            }
            div { class: "stage-layer space-left-pilaster",
                img { src: SPACE_LEFT_PILASTER, alt: "", decoding: "async" }
            }
            div { class: "stage-layer space-right-pilaster",
                img { src: SPACE_RIGHT_PILASTER, alt: "", decoding: "async" }
            }
            div { class: "stage-layer space-outer-trim",
                img { src: SPACE_OUTER_TRIM, alt: "", decoding: "async" }
            }
            div { class: "stage-layer space-inlaid-floor",
                div { class: "space-inlaid-floor__inner",
                    img { src: SPACE_INLAID_FLOOR, alt: "", decoding: "async" }
                }
            }
            div { class: "stage-layer space-plinth",
                div { class: "space-plinth__inner",
                    img { src: SPACE_PLINTH, alt: "", decoding: "async" }
                }
            }
        }
    }
}

/// Renders the exhibit's central artwork matching `artifact_key`.
/// Exhibits added in `museum.json` without custom SVGs render a clean vector medallion automatically.
#[component]
fn ExhibitArtifact(exhibit: &'static Exhibit) -> Element {
    if let Some(asset) = artifact_asset(&exhibit.artifact_key) {
        return rsx! {
            div { class: "artifact-stage", aria_hidden: "true",
                img { src: asset, alt: "" }
            }
        };
    }

    match &*exhibit.artifact_key {
        "james_webb" => rsx! {
            div { class: "artifact-stage", aria_hidden: "true",
                div { class: "jwst-sunshield",
                    div { class: "jwst-sunshield__inner",
                        img { src: JWST_SUNSHIELD, alt: "", decoding: "async" }
                    }
                }
                div { class: "jwst-platform",
                    div { class: "jwst-platform__inner",
                        img { src: JWST_PLATFORM, alt: "", decoding: "async" }
                    }
                }
                div { class: "jwst-mirror-wrap",
                    div { class: "jwst-mirror-rot",
                        div { class: "jwst-mirror__inner",
                            img { src: JWST_PRIMARY_MIRROR, alt: "", decoding: "async" }
                        }
                    }
                }
                div { class: "jwst-secondary",
                    div { class: "jwst-secondary__inner",
                        img { src: JWST_SECONDARY_SUPPORT, alt: "", decoding: "async" }
                    }
                }
            }
        },
        _ => rsx! {
            div { class: "artifact-stage", aria_hidden: "true",
                div {
                    class: if exhibit.is_prospective() {
                        "artifact-fallback artifact-fallback--prospective"
                    } else {
                        "artifact-fallback"
                    },
                    span { class: "artifact-fallback__year", "{exhibit.year}" }
                    span { class: "artifact-fallback__tag",
                        if exhibit.is_prospective() {
                            "PROSPECTIVE"
                        } else {
                            "{exhibit.category}"
                        }
                    }
                }
            }
        },
    }
}
