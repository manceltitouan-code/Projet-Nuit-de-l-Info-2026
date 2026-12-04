use dioxus::prelude::*;
use ui::App;

#[cfg(feature = "server")]
mod terminal;

const FAVICON: Asset = asset!("/assets/favicon.svg");

#[cfg(feature = "server")]
mod server {
    use std::collections::VecDeque;
    use std::process::ExitCode;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use api::quiz::QUESTIONS_PER_GAME;
    use api::scoreboard::Scoreboard;
    use dioxus::server::axum::routing::{get, post};
    use dioxus::server::axum::{
        body::{to_bytes, Body},
        extract::{DefaultBodyLimit, Request, State},
        http::{header, Method, StatusCode},
        middleware::{self, Next},
        response::{IntoResponse, Response},
        Router,
    };
    use dioxus::server::{Bytes, DioxusRouterExt, ServeConfig};
    use tokio::net::TcpListener;
    use tokio::sync::Semaphore;

    /// Hard cap on request body size (4 KiB — sufficient for forms/quiz votes).
    const MAX_BODY_BYTES: usize = 4 * 1024;
    /// Hard cap on concurrent in-flight requests to keep peak RSS bounded under load.
    const MAX_IN_FLIGHT_REQUESTS: usize = 64;
    /// Hard cap on per-request handling time (aligned with CONSTRAINTS.md §6: < 10 s).
    const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
    /// Bounded in-memory SSR HTML cache: max cached routes.
    const SSR_CACHE_MAX_ENTRIES: usize = 64;
    /// Bounded in-memory SSR HTML cache: max total bytes across all cached HTML pages (512 KiB).
    const SSR_CACHE_MAX_TOTAL_BYTES: usize = 512 * 1024;
    /// Maximum size of a single cacheable SSR HTML response (64 KiB).
    const SSR_CACHE_MAX_ENTRY_BYTES: usize = 64 * 1024;

    /// Strictly bounded, read-only-filesystem-safe, zero-copy (`Bytes`) SSR HTML cache.
    #[derive(Default)]
    struct SsrCache {
        entries: VecDeque<(Box<str>, Bytes)>,
        total_bytes: usize,
    }

    impl SsrCache {
        fn get(&self, path: &str) -> Option<Bytes> {
            self.entries
                .iter()
                .find(|(k, _)| &**k == path)
                .map(|(_, v)| v.clone())
        }

        fn insert(&mut self, path: &str, body: Bytes) {
            if body.len() > SSR_CACHE_MAX_ENTRY_BYTES {
                return;
            }
            if let Some(pos) = self.entries.iter().position(|(k, _)| &**k == path) {
                if let Some((_, old)) = self.entries.remove(pos) {
                    self.total_bytes = self.total_bytes.saturating_sub(old.len());
                }
            }
            while self.entries.len() >= SSR_CACHE_MAX_ENTRIES
                || self.total_bytes.saturating_add(body.len()) > SSR_CACHE_MAX_TOTAL_BYTES
            {
                let Some((_, evicted)) = self.entries.pop_front() else {
                    break;
                };
                self.total_bytes = self.total_bytes.saturating_sub(evicted.len());
            }
            self.total_bytes = self.total_bytes.saturating_add(body.len());
            self.entries.push_back((path.into(), body));
        }
    }

    #[derive(Clone)]
    struct ServerLimits {
        in_flight: Arc<Semaphore>,
        ssr_cache: Arc<Mutex<SsrCache>>,
    }

    fn is_cacheable_ssr_path(path: &str) -> bool {
        !path.starts_with("/assets/") && !path.starts_with("/api/")
    }

    async fn guard_and_cache_ssr(
        State(limits): State<ServerLimits>,
        req: Request,
        next: Next,
    ) -> Response {
        let Ok(_permit) = limits.in_flight.clone().try_acquire_owned() else {
            return (StatusCode::SERVICE_UNAVAILABLE, "Server busy").into_response();
        };

        let is_get = req.method() == Method::GET;
        let cache_key = if is_get && is_cacheable_ssr_path(req.uri().path()) {
            Some(req.uri().path().to_owned())
        } else {
            None
        };

        if let Some(ref key) = cache_key {
            if let Ok(cache) = limits.ssr_cache.lock() {
                if let Some(html) = cache.get(key) {
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                        .body(Body::from(html))
                        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
                }
            }
        }

        let Ok(response) = tokio::time::timeout(REQUEST_TIMEOUT, next.run(req)).await else {
            return (StatusCode::GATEWAY_TIMEOUT, "Request timed out").into_response();
        };

        let Some(key) = cache_key else {
            return response;
        };

        let is_html_ok = response.status() == StatusCode::OK
            && response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .is_some_and(|ct| ct.starts_with("text/html"));

        if !is_html_ok {
            return response;
        }

        let (parts, body) = response.into_parts();
        let Ok(bytes) = to_bytes(body, SSR_CACHE_MAX_ENTRY_BYTES).await else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };

        if let Ok(mut cache) = limits.ssr_cache.lock() {
            cache.insert(&key, bytes.clone());
        }

        Response::from_parts(parts, Body::from(bytes))
    }

    type Board = Arc<Mutex<Scoreboard>>;

    fn parse_field(body: &str, key: &str) -> Option<usize> {
        body.split('&')
            .find_map(|kv| kv.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
    }

    fn json(board: &Scoreboard) -> Response {
        (
            [(header::CONTENT_TYPE, "application/json")],
            board.to_json(),
        )
            .into_response()
    }

    /// `POST /api/quiz/score` with body `score=3&total=5`.
    async fn post_score(State(board): State<Board>, body: String) -> Response {
        let (Some(score), Some(total)) = (parse_field(&body, "score"), parse_field(&body, "total"))
        else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        if total != QUESTIONS_PER_GAME {
            return StatusCode::BAD_REQUEST.into_response();
        }
        let Ok(mut board) = board.lock() else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        if !board.record(score) {
            return StatusCode::BAD_REQUEST.into_response();
        }
        json(&board)
    }

    /// `GET /api/quiz/stats`.
    async fn get_stats(State(board): State<Board>) -> Response {
        match board.lock() {
            Ok(board) => json(&board),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    /// Launches the fullstack server on a single-threaded Tokio runtime with
    /// capped blocking threads, bounded concurrency, and a zero-copy SSR cache.
    pub fn run(app: fn() -> super::Element) -> ExitCode {
        let Ok(rt) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .max_blocking_threads(4)
            .thread_stack_size(256 * 1024)
            .thread_keep_alive(Duration::from_secs(5))
            .build()
        else {
            return ExitCode::FAILURE;
        };

        rt.block_on(async move {
            let addr = dioxus::cli_config::fullstack_address_or_localhost();
            let Ok(listener) = TcpListener::bind(addr).await else {
                return ExitCode::FAILURE;
            };

            let limits = ServerLimits {
                in_flight: Arc::new(Semaphore::new(MAX_IN_FLIGHT_REQUESTS)),
                ssr_cache: Arc::new(Mutex::new(SsrCache::default())),
            };

            let board: Board = Arc::new(Mutex::new(Scoreboard::default()));
            let api_routes = Router::new()
                .route("/api/quiz/score", post(post_score))
                .route("/api/quiz/stats", get(get_stats))
                .with_state(board);

            let router = Router::new()
                .serve_dioxus_application(ServeConfig::new(), app)
                .merge(api_routes)
                .layer(middleware::from_fn_with_state(limits, guard_and_cache_ssr))
                // Outside the SSR cache, which is keyed by path only: a terminal client
                // must be answered in plain text and never receive cached HTML.
                .layer(middleware::from_fn(super::terminal::negotiate))
                .layer(DefaultBodyLimit::max(MAX_BODY_BYTES));

            if dioxus::server::axum::serve(listener, router).await.is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn ssr_cache_respects_entry_and_byte_bounds() {
            let mut cache = SsrCache::default();

            // Oversize entry (> 64 KiB) is never stored
            let huge = Bytes::from(vec![b'x'; SSR_CACHE_MAX_ENTRY_BYTES + 1]);
            cache.insert("/huge", huge);
            assert!(cache.get("/huge").is_none());
            assert_eq!(cache.total_bytes, 0);

            // Insert 20 entries of 32 KiB each (640 KiB > 512 KiB budget)
            for i in 0..20 {
                let path = format!("/exhibit/{i}");
                cache.insert(&path, Bytes::from(vec![b'a'; 32 * 1024]));
                assert!(cache.total_bytes <= SSR_CACHE_MAX_TOTAL_BYTES);
                assert!(cache.entries.len() <= SSR_CACHE_MAX_ENTRIES);
            }

            // Oldest entries were evicted; newest entry is present
            assert!(cache.get("/exhibit/0").is_none());
            assert!(cache.get("/exhibit/19").is_some());
        }
    }
}

#[cfg(feature = "server")]
fn main() -> std::process::ExitCode {
    server::run(WebApp)
}

/// Client (WASM) entry point.
#[cfg(not(feature = "server"))]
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
