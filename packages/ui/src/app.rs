//! Shared application root: state, routes and pages used by every platform
//! (web, desktop). Platform crates only launch [`App`].

use std::borrow::Cow;

use crate::lang::{use_lang, use_lang_provider};
use crate::tunnel::use_tunnel_provider;
use api::{catalog_for, WingKind};
use dioxus::prelude::*;

use crate::{HallView, MuseumShell, RoomView};

mod routing {
    // The `Routable` derive generates code after an early return, which rustc flags.
    #![allow(unreachable_code)]
    use super::{ExhibitRoom, Hall};
    use dioxus::prelude::*;

    #[derive(Debug, Clone, Routable, PartialEq)]
    #[rustfmt::skip]
    pub enum Route {
        #[route("/")]
        Hall {},
        #[route("/exhibit/:id")]
        ExhibitRoom { id: String },
    }
}

pub use routing::Route;

#[derive(Clone, Copy)]
struct AppState {
    map_open: Signal<bool>,
    guided_tour: Signal<bool>,
}

/// Application root shared by all platforms: provides state and mounts the router.
#[component]
pub fn App() -> Element {
    let lang = use_lang_provider();
    use_tunnel_provider();

    let state = AppState {
        map_open: use_signal(|| false),
        guided_tour: use_signal(|| false),
    };
    use_context_provider(|| state);

    rsx! {
        document::Title { "{catalog_for(lang()).museum_name}" }
        Router::<Route> {}
    }
}

#[component]
fn Hall() -> Element {
    let nav = use_navigator();
    let mut state = use_context::<AppState>();
    let lang = use_lang();
    let cat = catalog_for(lang());

    rsx! {
        MuseumShell {
            can_go_back: false,
            breadcrumb: Cow::Borrowed(cat.hall.breadcrumb),
            current_exhibit_id: None,
            map_open: state.map_open,
            on_back: move |()| {},
            on_home: move |()| {
                state.guided_tour.set(false);
                nav.push(Route::Hall {});
            },
            on_select_exhibit: move |id: &'static str| {
                nav.push(Route::ExhibitRoom { id: id.to_string() });
            },

            HallView {
                on_enter_wing: move |wing: WingKind| {
                    state.guided_tour.set(false);
                    if let Some(exhibit) = cat.first_in_wing(wing) {
                        nav.push(Route::ExhibitRoom {
                            id: exhibit.id.to_string(),
                        });
                    }
                },
                on_start_tour: move |()| {
                    state.guided_tour.set(true);
                    if let Some(exhibit) = cat.first_in_wing(WingKind::Permanent) {
                        nav.push(Route::ExhibitRoom {
                            id: exhibit.id.to_string(),
                        });
                    }
                },
                on_open_map: move |()| state.map_open.set(true),
            }
        }
    }
}

#[component]
fn ExhibitRoom(id: String) -> Element {
    let nav = use_navigator();
    let mut state = use_context::<AppState>();
    let lang = use_lang();
    let ui = lang().ui();
    let cat = catalog_for(lang());

    let Some(exhibit) = cat
        .exhibit_by_id(&id)
        .or_else(|| cat.first_in_wing(WingKind::Permanent))
    else {
        return rsx! {
            div { class: "museum-viewport", "{ui.no_room}" }
        };
    };

    let wing_prefix = cat
        .wing_info(exhibit.wing)
        .map_or(ui.exposition_fallback, |w| w.breadcrumb_prefix);
    let breadcrumb = Cow::Owned(format!(
        "{wing_prefix}  /  {} {}",
        ui.room_word_upper, exhibit.room_number
    ));

    rsx! {
        MuseumShell {
            can_go_back: true,
            breadcrumb,
            current_exhibit_id: Some(exhibit.id),
            map_open: state.map_open,
            on_back: move |()| {
                state.guided_tour.set(false);
                nav.push(Route::Hall {});
            },
            on_home: move |()| {
                state.guided_tour.set(false);
                nav.push(Route::Hall {});
            },
            on_select_exhibit: move |target_id: &'static str| {
                nav.push(Route::ExhibitRoom {
                    id: target_id.to_string(),
                });
            },

            RoomView {
                exhibit,
                guided_tour: (state.guided_tour)(),
                on_home: move |()| {
                    state.guided_tour.set(false);
                    nav.push(Route::Hall {});
                },
                on_select_exhibit: move |target_id: &'static str| {
                    nav.push(Route::ExhibitRoom {
                        id: target_id.to_string(),
                    });
                },
                on_open_map: move |()| state.map_open.set(true),
            }
        }
    }
}
