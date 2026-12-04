use dioxus::prelude::*;
use ui::App;

#[cfg(feature = "server")]
mod terminal;

const FAVICON: Asset = asset!("/assets/favicon.svg");

fn main() {
    // Server: terminal clients are answered before reaching the Dioxus router.
    #[cfg(feature = "server")]
    dioxus::serve(|| async {
        use dioxus::server::axum::middleware;

        Ok(dioxus::server::router(WebApp).layer(middleware::from_fn(terminal::negotiate)))
    });

    #[cfg(not(feature = "server"))]
    dioxus::launch(WebApp);
}

#[component]
fn WebApp() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        App {}
    }
}
