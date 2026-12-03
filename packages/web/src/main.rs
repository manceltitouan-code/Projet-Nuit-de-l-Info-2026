use dioxus::prelude::*;
use ui::App;

const FAVICON: Asset = asset!("/assets/favicon.svg");

fn main() {
    dioxus::launch(WebApp);
}

#[component]
fn WebApp() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        App {}
    }
}
