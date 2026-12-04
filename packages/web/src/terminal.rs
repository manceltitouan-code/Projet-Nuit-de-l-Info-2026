//! Terminal (`curl`) version of the museum.
//!
//! Same server, same data (`api::catalog`), different rendering: an Axum layer
//! answers terminal clients with 80-column ANSI text and lets browsers through.

use std::fmt::Write;

use api::{catalog, MuseumCatalog, WingKind};
use dioxus::server::axum::{
    extract::Request,
    http::{header, HeaderMap, HeaderValue, Method},
    middleware::Next,
    response::{IntoResponse, Response},
};

const WIDTH: usize = 80;
/// Longest `Host` header echoed back, so that command lines stay within `WIDTH`.
const MAX_HOST: usize = 56;
const TERMINAL_AGENTS: [&str; 3] = ["curl/", "wget/", "httpie/"];

// 256-colour ANSI palette matching the web hall.
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const GOLD: &str = "\x1b[38;5;222m";
const CREAM: &str = "\x1b[38;5;230m";
const GREEN: &str = "\x1b[38;5;108m";
const TERRA: &str = "\x1b[38;5;173m";
const PEACH: &str = "\x1b[38;5;223m";
const MUTED: &str = "\x1b[38;5;151m";

/// One wing doorway, 28 columns wide. `░` is the light coming from the room.
const DOOR: [&str; 7] = [
    "      ╭──────▄▄▄▄──────╮    ",
    "   ╭──╯░░░░░░░░░░░░░░░░╰──╮ ",
    "   │▐█▌░░░░░░░░░░░░░░░░▐█▌│ ",
    "   │▐█▌░░░░░░░∩∩░░░░░░░▐█▌│ ",
    "   │▐•▌░░░░░░░░░░░░░░░░▐•▌│ ",
    "   │▐█▌░░░░░░░░░░░░░░░░▐█▌│ ",
    "   │▐█▌░░░░░░░░░░░░░░░░▐█▌│ ",
];

/// Robert, standing between the two doors (18 columns wide).
const ROBERT: [&str; 7] = [
    "                  ",
    "                  ",
    "        o         ",
    "     ╭──┴──╮      ",
    "     │ ^_^ │      ",
    "     ╰─────╯      ",
    "      Robert      ",
];

/// Axum middleware: answers `GET /` in plain text for terminal clients.
pub async fn negotiate(request: Request, next: Next) -> Response {
    let is_home = request.uri().path() == "/"
        && (request.method() == Method::GET || request.method() == Method::HEAD);
    if !is_home {
        return next.run(request).await;
    }

    let mut response = if is_terminal(request.headers()) {
        let body = render_hall(catalog(), &base_url(request.headers()));
        ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body).into_response()
    } else {
        next.run(request).await
    };
    // The same URL has two representations: shared caches must not mix them.
    response
        .headers_mut()
        .append(header::VARY, HeaderValue::from_static("user-agent, accept"));
    response
}

fn header_str(headers: &HeaderMap, name: impl header::AsHeaderName) -> &str {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
}

/// A terminal client announces itself and does not ask for HTML.
fn is_terminal(headers: &HeaderMap) -> bool {
    let agent = header_str(headers, header::USER_AGENT).to_ascii_lowercase();
    TERMINAL_AGENTS.iter().any(|a| agent.starts_with(a))
        && !header_str(headers, header::ACCEPT).contains("text/html")
}

/// Public URL of the site, used to print copy-pastable commands.
fn base_url(headers: &HeaderMap) -> String {
    let host = header_str(headers, header::HOST);
    let safe = !host.is_empty()
        && host.len() <= MAX_HOST
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c));
    let scheme = if header_str(headers, "x-forwarded-proto") == "https" {
        "https"
    } else {
        "http"
    };
    format!("{scheme}://{}", if safe { host } else { "<site>" })
}

/// Greedy word wrap, counting characters (all glyphs used are single-width).
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            // French punctuation (" !", " :") must not start a line.
            Some(line)
                if line.chars().count() + 1 + word.chars().count() <= width
                    || matches!(word, "!" | "?" | ":" | ";") =>
            {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

fn centered(out: &mut String, style: &str, text: &str) {
    let pad = WIDTH.saturating_sub(text.chars().count()) / 2;
    // Writing to a `String` cannot fail.
    let _ = writeln!(out, "{:pad$}{style}{text}{RESET}", "");
}

fn rule(out: &mut String) {
    let _ = writeln!(out, "{GREEN}{}{RESET}", "─".repeat(WIDTH));
}

/// Colours a doorway line: frame in the wing colour, opening in its light colour.
fn paint(out: &mut String, line: &str, frame: &str, light: &str) {
    let mut current = "";
    for c in line.chars() {
        let colour = if matches!(c, '░' | '∩') {
            light
        } else {
            frame
        };
        if colour != current {
            out.push_str(colour);
            current = colour;
        }
        out.push(c);
    }
}

fn render_hall(cat: &MuseumCatalog, url: &str) -> String {
    let hall = &cat.hall;
    let mut out = String::with_capacity(6 * 1024);

    // Title and purpose
    out.push('\n');
    centered(
        &mut out,
        &format!("{BOLD}{GOLD}"),
        &format!("∩  {}", cat.museum_name.to_uppercase()),
    );
    centered(&mut out, MUTED, &cat.period_label);
    out.push('\n');
    for line in &cat.terminal.purpose {
        centered(&mut out, CREAM, line);
    }
    out.push('\n');
    rule(&mut out);

    // Scene badges
    let left = format!("[ {}  {} ]", hall.scene_number, hall.scene_title);
    let right = "[ ◇ EXPLORATION ]";
    let gap = WIDTH.saturating_sub(left.chars().count() + right.chars().count() + 2);
    let _ = writeln!(out, " {BOLD}{CREAM}{left}{:gap$}{right}{RESET}", "");

    // The two doors and Robert
    for (door, robert) in DOOR.iter().zip(ROBERT) {
        out.push_str("   ");
        paint(&mut out, door, GREEN, GOLD);
        let _ = write!(out, "{CREAM}{robert}");
        paint(&mut out, door, TERRA, PEACH);
        let _ = writeln!(out, "{RESET}");
    }
    let plaque = |kind| {
        cat.wing_info(kind)
            .map_or_else(String::new, |w| format!("[ {} {} ]", w.number, w.title))
    };
    let _ = writeln!(
        out,
        "   {BOLD}{GOLD}{:^28}{:18}{TERRA}{:^28}{RESET}",
        plaque(WingKind::Permanent),
        "",
        plaque(WingKind::Temporary),
    );
    let _ = writeln!(out, "{MUTED}{}{RESET}", "▔".repeat(WIDTH));

    // Wing descriptions
    let _ = writeln!(out, " {BOLD}{GOLD}{}{RESET}", hall.wings_heading);
    for wing in &cat.wings {
        let colour = match wing.id {
            WingKind::Permanent => GREEN,
            WingKind::Temporary => TERRA,
        };
        let rooms = cat.exhibits_in_wing(wing.id).count();
        let _ = writeln!(
            out,
            "\n {BOLD}{colour}{} {}{RESET}{MUTED}  ·  {rooms} salles{RESET}",
            wing.number, wing.title
        );
        for line in wrap(&wing.description, WIDTH - 4) {
            let _ = writeln!(out, "    {CREAM}{line}{RESET}");
        }
    }

    // Floor plan
    let _ = writeln!(
        out,
        "
 {BOLD}{GOLD}PLAN DU MUSÉE{RESET}{MUTED}                                                    N ↑{RESET}
        {GREEN}┌──────────────┐{CREAM}┌──────────┐{TERRA}┌──────────────┐{RESET}
        {GREEN}│ 01 Permanent │{CREAM}│   Hall   │{TERRA}│ 02 Tempor.   │{RESET}
        {GREEN}└──────────────┘{CREAM}└────●─────┘{TERRA}└──────────────┘{RESET}
                             {BOLD}{GOLD}Vous êtes ici{RESET} {MUTED}: {}{RESET}
",
        hall.minimap_label
    );

    // Robert's message
    rule(&mut out);
    let _ = writeln!(out, " {BOLD}{GOLD}{}{RESET}", hall.robert_role);
    for line in wrap(&cat.terminal.robert_greeting, WIDTH - 2) {
        let _ = writeln!(out, " {CREAM}{line}{RESET}");
    }
    rule(&mut out);

    // Commands: list only the paths that really answer.
    let _ = writeln!(out, " {BOLD}{GOLD}COMMANDES DISPONIBLES{RESET}");
    let _ = writeln!(out, "   {BOLD}curl -sL {url}/{RESET}");
    let _ = writeln!(out, "       {MUTED}Afficher le hall d’entrée{RESET}");

    let _ = writeln!(out, "\n {MUTED}{}{RESET}", hall.breadcrumb);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(agent: &str, accept: &str) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in [(header::USER_AGENT, agent), (header::ACCEPT, accept)] {
            map.insert(name, HeaderValue::from_str(value).expect("valid header"));
        }
        map
    }

    fn visible(line: &str) -> String {
        let mut out = String::new();
        let mut escape = false;
        for c in line.chars() {
            match c {
                '\x1b' => escape = true,
                'm' if escape => escape = false,
                _ if !escape => out.push(c),
                _ => {}
            }
        }
        out
    }

    #[test]
    fn only_terminal_clients_get_text() {
        assert!(is_terminal(&headers("curl/8.5.0", "*/*")));
        assert!(is_terminal(&headers("Wget/1.21", "*/*")));
        assert!(!is_terminal(&headers("curl/8.5.0", "text/html")));
        assert!(!is_terminal(&headers("Mozilla/5.0", "text/html,*/*")));
        assert!(!is_terminal(&HeaderMap::new()));
    }

    #[test]
    fn hall_fits_80_columns() {
        let url = format!("https://{}", "a".repeat(MAX_HOST));
        let screen = render_hall(catalog(), &url);
        for line in screen.lines().map(visible) {
            assert!(line.chars().count() <= WIDTH, "too wide: {line}");
        }
    }

    #[test]
    fn art_rows_have_fixed_width() {
        assert!(DOOR.iter().all(|l| l.chars().count() == 28));
        assert!(ROBERT.iter().all(|l| l.chars().count() == 18));
    }

    #[test]
    fn unsafe_host_is_not_echoed() {
        let mut map = HeaderMap::new();
        map.insert(header::HOST, HeaderValue::from_static("a b;rm"));
        assert_eq!(base_url(&map), "http://<site>");
    }
}
