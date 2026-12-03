//! Compact interactive architectural minimap ("Mini-plan du musée").

use api::WingKind;
use dioxus::prelude::*;

use super::assets::{ICON_MAP_SMALL, MINIMAP_HALL, MINIMAP_PERMANENT};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimapLocation {
    Hall,
    Wing(WingKind),
}

#[component]
pub fn MuseumMinimap(
    location: MinimapLocation,
    location_label: &'static str,
    on_open_map: EventHandler<()>,
) -> Element {
    let map_svg = match location {
        MinimapLocation::Hall | MinimapLocation::Wing(WingKind::Temporary) => MINIMAP_HALL,
        MinimapLocation::Wing(WingKind::Permanent) => MINIMAP_PERMANENT,
    };

    rsx! {
        button {
            r#type: "button",
            class: "minimap-card",
            aria_label: "Ouvrir le plan complet du musée",
            onclick: move |_| on_open_map.call(()),
            div { class: "minimap-card__head",
                img {
                    src: ICON_MAP_SMALL,
                    alt: "",
                    class: "btn-icon-13",
                    width: "13",
                    height: "13",
                }
                p { class: "minimap-card__title", "PLAN DU MUSÉE" }
                p { class: "minimap-card__compass", "N ↑" }
            }
            div { class: "minimap-card__body",
                div { class: "minimap-card__svg-wrap",
                    img {
                        src: map_svg,
                        alt: "Plan schématique des ailes du musée",
                        width: "98",
                        height: "61",
                    }
                    if matches!(location, MinimapLocation::Wing(WingKind::Temporary)) {
                        span { class: "minimap-card__temp-dot", aria_hidden: "true" }
                    }
                }
                div { class: "minimap-card__legend",
                    p { class: "minimap-card__here", "Vous êtes ici" }
                    p { class: "minimap-card__loc", "{location_label}" }
                }
            }
        }
    }
}
