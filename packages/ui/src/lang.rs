//! Language state: shared signal, browser persistence and `<html lang>` sync.

use api::Lang;
use dioxus::prelude::*;

const STORAGE_KEY: &str = "ndi-lang";

/// Provides the language signal to the whole tree. It starts in French so the
/// first render matches the server-rendered HTML, then restores the saved choice.
pub(crate) fn use_lang_provider() -> Signal<Lang> {
    let lang = use_signal(Lang::default);
    use_context_provider(|| lang);
    use_effect(move || {
        let mut lang = lang;
        spawn(async move {
            let mut ev = document::eval(&format!(
                r#"let saved = null; try {{ saved = localStorage.getItem("{STORAGE_KEY}"); }} catch {{}} dioxus.send(saved || navigator.language || "fr");"#
            ));
            if let Ok(tag) = ev.recv::<String>().await {
                let restored = Lang::from_tag(&tag);
                lang.set(restored);
                sync_html_lang(restored);
            }
        });
    });
    lang
}

pub(crate) fn use_lang() -> Signal<Lang> {
    use_context::<Signal<Lang>>()
}

/// Changes the language and persists the choice.
pub(crate) fn set_lang(mut lang: Signal<Lang>, next: Lang) {
    lang.set(next);
    sync_html_lang(next);
    let _ = document::eval(&format!(
        r#"try {{ localStorage.setItem("{STORAGE_KEY}", "{}"); }} catch {{}}"#,
        next.code()
    ));
}

fn sync_html_lang(lang: Lang) {
    let _ = document::eval(&format!(
        r#"document.documentElement.lang = "{}";"#,
        lang.code()
    ));
}
