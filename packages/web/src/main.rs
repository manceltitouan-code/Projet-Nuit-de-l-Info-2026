use api::{catalog, WingKind};
use dioxus::prelude::*;
use ui::{HallView, MuseumShell, RoomView};

mod routing {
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

use routing::Route;

#[derive(Clone, Copy)]
struct AppState {
    map_open: Signal<bool>,
    audio_enabled: Signal<bool>,
    guided_tour: Signal<bool>,
}

const FAVICON: Asset = asset!("/assets/favicon.ico");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let state = AppState {
        map_open: use_signal(|| false),
        audio_enabled: use_signal(|| true),
        guided_tour: use_signal(|| false),
    };
    use_context_provider(|| state);

    rsx! {
        document::Title { "{catalog().museum_name}" }
        document::Link { rel: "icon", href: FAVICON }

        Router::<Route> {}
    }
}

#[component]
fn Hall() -> Element {
    let nav = use_navigator();
    let mut state = use_context::<AppState>();
    let cat = catalog();

    rsx! {
        MuseumShell {
            can_go_back: false,
            breadcrumb: cat.hall.breadcrumb.clone(),
            current_exhibit_id: None,
            map_open: state.map_open,
            audio_enabled: state.audio_enabled,
            on_back: move |_| {},
            on_home: move |_| {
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
                            id: exhibit.id.clone(),
                        });
                    }
                },
                on_start_tour: move |_| {
                    state.guided_tour.set(true);
                    if let Some(exhibit) = cat.first_in_wing(WingKind::Permanent) {
                        nav.push(Route::ExhibitRoom {
                            id: exhibit.id.clone(),
                        });
                    }
                },
                on_open_map: move |_| state.map_open.set(true),
            }
        }
    }
}

#[component]
fn ExhibitRoom(id: String) -> Element {
    let nav = use_navigator();
    let mut state = use_context::<AppState>();
    let cat = catalog();

    let Some(exhibit) = cat
        .exhibit_by_id(&id)
        .or_else(|| cat.first_in_wing(WingKind::Permanent))
    else {
        return rsx! {
            div { class: "museum-viewport", "Aucune pièce disponible dans le catalogue." }
        };
    };

    let wing_prefix = cat
        .wing_info(exhibit.wing)
        .map(|w| w.breadcrumb_prefix.as_str())
        .unwrap_or("EXPOSITION");
    let breadcrumb = format!("{wing_prefix}  /  PIÈCE {}", exhibit.room_number);

    rsx! {
        MuseumShell {
            can_go_back: true,
            breadcrumb,
            current_exhibit_id: Some(exhibit.id.as_str()),
            map_open: state.map_open,
            audio_enabled: state.audio_enabled,
            on_back: move |_| {
                state.guided_tour.set(false);
                nav.push(Route::Hall {});
            },
            on_home: move |_| {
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
                audio_enabled: (state.audio_enabled)(),
                on_home: move |_| {
                    state.guided_tour.set(false);
                    nav.push(Route::Hall {});
                },
                on_select_exhibit: move |target_id: &'static str| {
                    nav.push(Route::ExhibitRoom {
                        id: target_id.to_string(),
                    });
                },
                on_open_map: move |_| state.map_open.set(true),
            }
        }
    }
}
