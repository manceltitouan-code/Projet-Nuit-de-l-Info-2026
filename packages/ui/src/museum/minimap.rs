//! Compact interactive architectural minimap ("Mini-plan du musée").

use crate::lang::use_lang;
use api::WingKind;
use dioxus::prelude::*;

use super::assets::{ICON_MAP_SMALL, MINIMAP_HALL, MINIMAP_PERMANENT, MINIMAP_TEMPORARY};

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
    let lang = use_lang();
    let ui = lang().ui();
    let map_svg = match location {
        MinimapLocation::Hall => MINIMAP_HALL,
        MinimapLocation::Wing(WingKind::Permanent) => MINIMAP_PERMANENT,
        MinimapLocation::Wing(WingKind::Temporary) => MINIMAP_TEMPORARY,
    };

    rsx! {
        button {
            r#type: "button",
            class: "minimap-card",
            aria_label: ui.minimap_open_aria,
            onclick: move |_| on_open_map.call(()),
            div { class: "minimap-card__head",
                img {
                    src: ICON_MAP_SMALL,
                    alt: "",
                    class: "btn-icon-13",
                    width: "13",
                    height: "13",
                }
                p { class: "minimap-card__title", "{ui.minimap_title}" }
                p { class: "minimap-card__compass", "N ↑" }
            }
            div { class: "minimap-card__body",
                div { class: "minimap-card__svg-wrap",
                    img {
                        src: map_svg,
                        alt: ui.minimap_alt,
                        width: "98",
                        height: "61",
                    }
                }
                div { class: "minimap-card__legend",
                    p { class: "minimap-card__here", "{ui.minimap_here}" }
                    p { class: "minimap-card__loc", "{location_label}" }
                }
            }
        }
    }
}
