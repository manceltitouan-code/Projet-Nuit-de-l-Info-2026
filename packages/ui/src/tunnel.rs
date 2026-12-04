//! Channel Tunnel mode: connection status, night theme and the demo crossing.

use api::{Lang, Ui};
use dioxus::prelude::*;

use crate::lang::{set_lang, use_lang};

/// Duration of each crossing step in milliseconds (demo timeline).
/// The family step has no fixed duration: it lasts as long as the quiz is open.
const STEPS: [(Phase, u32); 5] = [
    (Phase::Swell, 4_000),
    (Phase::Tunnel, 9_000),
    (Phase::British, 9_000),
    (Phase::France, 7_000),
    (Phase::Family, 0),
];

/// Polling interval while waiting for the family quiz to be closed.
const QUIZ_POLL_MS: u32 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Swell,
    Tunnel,
    British,
    France,
    Family,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notice {
    Offline,
    BackOnline,
    Swell,
    Tunnel,
    British,
    France,
    Family,
}

impl Notice {
    pub(crate) const fn text(self, ui: &'static Ui) -> &'static str {
        match self {
            Self::Offline => ui.notice_offline,
            Self::BackOnline => ui.notice_back_online,
            Self::Swell => ui.notice_swell,
            Self::Tunnel => ui.notice_tunnel,
            Self::British => ui.notice_british,
            Self::France => ui.notice_france,
            Self::Family => ui.notice_family,
        }
    }

    pub(crate) const fn class(self) -> &'static str {
        match self {
            Self::Offline => "status-banner status-banner--offline",
            Self::BackOnline | Self::France => "status-banner status-banner--ok",
            _ => "status-banner",
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct TunnelState {
    pub dark: Signal<bool>,
    pub swell: Signal<bool>,
    pub crossing: Signal<bool>,
    pub family_open: Signal<bool>,
    /// The quiz is only reachable once the crossing has reached the family break.
    pub quiz_unlocked: Signal<bool>,
    pub notice: Signal<Option<Notice>>,
    run: Signal<u32>,
}

impl TunnelState {
    fn apply(mut self, phase: Phase, lang: Signal<Lang>) {
        match phase {
            Phase::Swell => {
                self.swell.set(true);
                self.notice.set(Some(Notice::Swell));
            }
            Phase::Tunnel => {
                self.swell.set(false);
                self.dark.set(true);
                self.notice.set(Some(Notice::Tunnel));
            }
            Phase::British => {
                set_lang(lang, Lang::En);
                self.notice.set(Some(Notice::British));
            }
            Phase::France => {
                set_lang(lang, Lang::Fr);
                self.notice.set(Some(Notice::France));
            }
            Phase::Family => {
                self.quiz_unlocked.set(true);
                self.family_open.set(true);
                self.notice.set(Some(Notice::Family));
                clear_later(self.notice, Notice::Family, 10_000);
            }
        }
    }

    fn finish(mut self) {
        self.dark.set(false);
        self.swell.set(false);
        self.family_open.set(false);
        self.crossing.set(false);
    }
}

/// Waits `ms` milliseconds without any extra dependency (works on web and desktop).
async fn sleep_ms(ms: u32) {
    let mut ev = document::eval(&format!("setTimeout(() => dioxus.send(true), {ms});"));
    let _ = ev.recv::<bool>().await;
}

fn clear_later(mut notice: Signal<Option<Notice>>, which: Notice, ms: u32) {
    spawn(async move {
        sleep_ms(ms).await;
        if notice() == Some(which) {
            notice.set(None);
        }
    });
}

/// Provides the tunnel state and tracks the real browser connection status.
pub(crate) fn use_tunnel_provider() -> TunnelState {
    let state = TunnelState {
        dark: use_signal(|| false),
        swell: use_signal(|| false),
        crossing: use_signal(|| false),
        family_open: use_signal(|| false),
        quiz_unlocked: use_signal(|| false),
        notice: use_signal(|| None),
        run: use_signal(|| 0),
    };
    use_context_provider(|| state);

    use_effect(move || {
        let mut notice = state.notice;
        spawn(async move {
            let mut ev = document::eval(
                r#"
                const read = () => {
                    try {
                        const parsed = JSON.parse(localStorage.getItem("ndi-queue") || "[]");
                        return Array.isArray(parsed) ? parsed : [];
                    } catch {
                        return [];
                    }
                };
                const writeQueue = (q) => {
                    try { localStorage.setItem("ndi-queue", JSON.stringify(q)); } catch {}
                };
                window.ndiFlush = async () => {
                    if (window.ndiBusy) return null;
                    window.ndiBusy = true;
                    try {
                        while (read().length > 0) {
                            const s = read()[0];
                            let ok = false;
                            try {
                                const r = await fetch("/api/quiz/score", {
                                    method: "POST",
                                    headers: { "Content-Type": "application/x-www-form-urlencoded" },
                                    body: "score=" + s + "&total=5",
                                });
                                ok = r.status < 500;
                            } catch (e) {
                                ok = false;
                            }
                            if (!ok) break;
                            const q = read();
                            q.shift();
                            writeQueue(q);
                        }
                    } finally {
                        window.ndiBusy = false;
                    }
                    return read().length;
                };
                window.ndiQueue = async (score) => {
                    const q = read();
                    q.push(score);
                    writeQueue(q);
                    let prevBest = 0;
                    try { prevBest = Number(localStorage.getItem("ndi-best") || 0) || 0; } catch {}
                    const best = Math.max(score, prevBest);
                    try { localStorage.setItem("ndi-best", String(best)); } catch {}
                    const pending = await window.ndiFlush();
                    return [pending === null ? read().length : pending, best];
                };
                dioxus.send(navigator.onLine);
                window.addEventListener("online", () => { dioxus.send(true); window.ndiFlush(); });
                window.addEventListener("offline", () => dioxus.send(false));
                window.ndiFlush();
                "#,
            );
            let mut was_online = true;
            while let Ok(online) = ev.recv::<bool>().await {
                if !online {
                    notice.set(Some(Notice::Offline));
                } else if !was_online {
                    notice.set(Some(Notice::BackOnline));
                    clear_later(notice, Notice::BackOnline, 4_000);
                }
                was_online = online;
            }
        });
    });
    state
}

pub(crate) fn use_tunnel() -> TunnelState {
    use_context::<TunnelState>()
}

/// Starts the demo crossing, or stops it if it is already running.
///
/// The quiz is locked when a crossing starts and unlocked at the family break.
/// The crossing stays "on" (button pressed, night theme) until the quiz is closed.
pub(crate) fn toggle_crossing(mut state: TunnelState, lang: Signal<Lang>) {
    if (state.crossing)() {
        state.run.with_mut(|r| *r += 1);
        state.finish();
        state.notice.set(None);
        return;
    }

    let id = state.run.with_mut(|r| {
        *r += 1;
        *r
    });
    state.crossing.set(true);
    state.family_open.set(false);
    state.quiz_unlocked.set(false);
    spawn(async move {
        for (phase, wait) in STEPS {
            if (state.run)() != id {
                return;
            }
            state.apply(phase, lang);
            if phase == Phase::Family {
                while (state.family_open)() && (state.run)() == id {
                    sleep_ms(QUIZ_POLL_MS).await;
                }
            } else {
                sleep_ms(wait).await;
            }
        }
        if (state.run)() == id {
            state.finish();
        }
    });
}

/// Live region announcing connection and crossing events to everyone, including screen readers.
#[component]
pub(crate) fn StatusRegion() -> Element {
    let lang = use_lang();
    let ui = lang().ui();
    let tunnel = use_tunnel();

    rsx! {
        div { class: "status-region", role: "status", aria_live: "polite",
            if let Some(n) = (tunnel.notice)() {
                p { class: n.class(), "{n.text(ui)}" }
            }
        }
    }
}
