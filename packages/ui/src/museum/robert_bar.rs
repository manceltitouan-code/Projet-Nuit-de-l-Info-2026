//! Interactive dialogue bar for Robert, the museum guide & audioguide.

use dioxus::prelude::*;

use super::assets::{ICON_CLOSE, ICON_LISTEN, ICON_ROBERT_AVATAR, ICON_TOUR_ARROW};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RobertCtaKind {
    GuidedTour,
    Listen,
}

#[component]
pub fn RobertBar(
    role: &'static str,
    message: &'static str,
    cta_label: &'static str,
    cta_kind: RobertCtaKind,
    on_cta: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let cta_icon = match cta_kind {
        RobertCtaKind::GuidedTour => ICON_TOUR_ARROW,
        RobertCtaKind::Listen => ICON_LISTEN,
    };

    rsx! {
        section {
            class: "robert-bar",
            aria_label: "Dialogue avec Robert",
            div { class: "robert-bar__portrait",
                img {
                    src: ICON_ROBERT_AVATAR,
                    alt: "",
                    width: "15",
                    height: "15",
                }
            }
            div { class: "robert-bar__content",
                p { class: "robert-bar__role", "{role}" }
                p { class: "robert-bar__msg", "{message}" }
            }
            div { class: "robert-bar__actions",
                button {
                    r#type: "button",
                    class: "robert-bar__close",
                    aria_label: "Fermer le message de Robert",
                    onclick: move |_| on_close.call(()),
                    img {
                        src: ICON_CLOSE,
                        alt: "",
                        class: "btn-icon-13",
                        width: "13",
                        height: "13",
                    }
                }
                button {
                    r#type: "button",
                    class: "btn-primary",
                    onclick: move |_| on_cta.call(()),
                    img {
                        src: cta_icon,
                        alt: "",
                        class: "btn-icon-13",
                        width: "13",
                        height: "13",
                    }
                    span { "{cta_label}" }
                }
            }
        }
    }
}
