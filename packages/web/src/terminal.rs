//! Terminal (`curl`) version of the museum.
//!
//! Same server, same data (`api::catalog`), different rendering: an Axum layer
//! answers terminal clients with 80-column ANSI text and lets browsers through.
//!
//! Screens (all `GET`, no state):
//! - `/`                 the entrance hall and the list of commands;
//! - `/exhibit/<id>`     one room, with its previous / next / hall / map commands;
//! - `/plan`             the museum map: every wing and room, for quick travel.

use std::fmt::Write;
use std::sync::OnceLock;

use api::{catalog, Exhibit, MuseumCatalog, WingKind};
use dioxus::server::axum::{
    extract::Request,
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

const WIDTH: usize = 80;
/// Address printed in the copy-pastable commands: scheme, host and port, no trailing `/`.
///
/// Change it here, or override it at run time (no rebuild) with the `PUBLIC_URL`
/// environment variable, e.g. `PUBLIC_URL=https://musee.example.org` once deployed
/// (no port needed when it is the standard one).
///
/// The `Host` header is deliberately not used: behind the `dx serve` dev proxy or a
/// reverse proxy it is the *backend* address, not the one the visitor typed.
const DEFAULT_PUBLIC_URL: &str = "http://127.0.0.1:8080";
const PUBLIC_URL_ENV: &str = "PUBLIC_URL";
/// Longest accepted public URL. Longer commands still work but the terminal wraps them.
const MAX_URL: usize = 64;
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
/// Bold gold, as a single sequence (headings).
const HEADING: &str = "\x1b[1;38;5;222m";
/// Bold cream, as a single sequence (titles).
const TITLE: &str = "\x1b[1;38;5;230m";
/// Dark text on a gold background: the "fiction" seal.
const FICTION: &str = "\x1b[1;38;5;235;48;5;222m";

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

/// Robert's face when he talks in a room (7 columns wide).
const ROBERT_FACE: [&str; 3] = ["╭─────╮", "│ ^_^ │", "╰─────╯"];
/// Text width next to the face: 1 margin + 7 face + 2 gap + text = `WIDTH`.
const ROBERT_TEXT: usize = WIDTH - 10;

/// Total width of the central medallion.
const OVAL_WIDTH: usize = 37;
/// Rows of the medallion: `(indent, left edge, interior width, fill, right edge)`.
/// The interior of rows 4, 5 and 6 holds the year, the theme and the fiction seal.
const OVAL: [(usize, &str, usize, char, &str); 10] = [
    (6, "╭", 23, '─', "╮"),
    (3, "╭──╯", 23, ' ', "╰──╮"),
    (1, "╭─╯", 29, ' ', "╰─╮"),
    (1, "│", 33, ' ', "│"),
    (1, "│", 33, ' ', "│"),
    (1, "│", 33, ' ', "│"),
    (1, "│", 33, ' ', "│"),
    (1, "╰─╮", 29, ' ', "╭─╯"),
    (3, "╰──╮", 23, ' ', "╭──╯"),
    (6, "╰", 23, '─', "╯"),
];

/// Width of the plinth the medallion stands on.
const PLINTH_WIDTH: usize = 56;

/// A screen of the terminal museum, parsed from the request path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen<'a> {
    Hall,
    Plan,
    Exhibit(&'a str),
}

/// Maps a request path to a screen. Other paths (assets, API, web routes) are not ours.
fn parse(path: &str) -> Option<Screen<'_>> {
    match path.trim_end_matches('/') {
        "" => Some(Screen::Hall),
        "/plan" => Some(Screen::Plan),
        other => other
            .strip_prefix("/exhibit/")
            .filter(|id| !id.contains('/'))
            .map(Screen::Exhibit),
    }
}

/// Axum middleware: answers the museum screens in plain text for terminal clients.
pub async fn negotiate(request: Request, next: Next) -> Response {
    let (negotiated, reply) = answer(&request);

    let mut response = match reply {
        Some((status, body)) => (
            status,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            body,
        )
            .into_response(),
        None => next.run(request).await,
    };
    // The same URL has two representations: shared caches must not mix them.
    if negotiated {
        response
            .headers_mut()
            .append(header::VARY, HeaderValue::from_static("user-agent, accept"));
    }
    response
}

/// `(negotiated, reply)`: whether the path has a terminal representation, and the
/// text reply when the client is a terminal.
fn answer(request: &Request) -> (bool, Option<(StatusCode, String)>) {
    let is_read = request.method() == Method::GET || request.method() == Method::HEAD;
    let Some(screen) = parse(request.uri().path()).filter(|_| is_read) else {
        return (false, None);
    };
    let reply = is_terminal(request.headers()).then(|| render(screen, public_url()));
    (true, reply)
}

/// Renders a screen. An unknown room answers 404 with a way out.
fn render(screen: Screen<'_>, url: &str) -> (StatusCode, String) {
    let cat = catalog();
    match screen {
        Screen::Hall => (StatusCode::OK, render_hall(cat, url)),
        Screen::Plan => (StatusCode::OK, render_plan(cat, url)),
        Screen::Exhibit(id) => cat.exhibit_by_id(id).map_or_else(
            || (StatusCode::NOT_FOUND, render_not_found(url)),
            |exhibit| (StatusCode::OK, render_room(cat, exhibit, url)),
        ),
    }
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

static PUBLIC_URL: OnceLock<String> = OnceLock::new();

/// Public URL of the site, used to print copy-pastable commands.
/// Read once from `PUBLIC_URL`, falling back to [`DEFAULT_PUBLIC_URL`].
fn public_url() -> &'static str {
    PUBLIC_URL.get_or_init(|| resolve_public_url(std::env::var(PUBLIC_URL_ENV).ok().as_deref()))
}

/// Cleans the configured URL; anything invalid falls back to the default.
fn resolve_public_url(configured: Option<&str>) -> String {
    configured
        .map(|url| url.trim().trim_end_matches('/'))
        .filter(|url| is_valid_url(url))
        .unwrap_or(DEFAULT_PUBLIC_URL)
        .to_owned()
}

/// `http(s)://host[:port]`, limited to characters that are safe to print in a command.
fn is_valid_url(url: &str) -> bool {
    let host = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    host.is_some_and(|host| !host.is_empty())
        && url.len() <= MAX_URL
        && url
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c) || matches!(c, '/' | '_'))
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

/// Cuts `text` to `max` characters, ending with `…` when something was removed.
fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    text.chars()
        .take(max.saturating_sub(1))
        .chain(std::iter::once('…'))
        .collect()
}

/// Centres `text` in `width` columns, padding with spaces on both sides.
fn centre(text: &str, width: usize) -> String {
    let free = width.saturating_sub(text.chars().count());
    format!(
        "{}{text}{}",
        " ".repeat(free / 2),
        " ".repeat(free - free / 2)
    )
}

fn centered(out: &mut String, style: &str, text: &str) {
    let pad = WIDTH.saturating_sub(text.chars().count()) / 2;
    // Writing to a `String` cannot fail.
    let _ = writeln!(out, "{:pad$}{style}{text}{RESET}", "");
}

fn rule(out: &mut String) {
    let _ = writeln!(out, "{GREEN}{}{RESET}", "─".repeat(WIDTH));
}

/// Wing colour: green for the permanent wing, terracotta for the temporary one.
const fn wing_colour(kind: WingKind) -> &'static str {
    match kind {
        WingKind::Permanent => GREEN,
        WingKind::Temporary => TERRA,
    }
}

/// Museum name and period, centred.
fn masthead(out: &mut String, cat: &MuseumCatalog) {
    out.push('\n');
    centered(
        out,
        &format!("{BOLD}{GOLD}"),
        &format!("∩  {}", cat.museum_name.to_uppercase()),
    );
    centered(out, MUTED, &cat.period_label);
}

/// Scene badge on the left, mode badge on the right.
fn badges(out: &mut String, left: &str, right: &str) {
    let gap = WIDTH.saturating_sub(left.chars().count() + right.chars().count() + 2);
    let _ = writeln!(out, " {BOLD}{CREAM}{left}{:gap$}{right}{RESET}", "");
}

/// One copy-pastable command with its description underneath.
fn command(out: &mut String, colour: &str, url: &str, path: &str, label: &str) {
    let _ = writeln!(out, "   {BOLD}{colour}curl -sL {url}{path}{RESET}");
    let _ = writeln!(out, "       {MUTED}{label}{RESET}");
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

// ───────────────────────────────── Hall ─────────────────────────────────

fn render_hall(cat: &MuseumCatalog, url: &str) -> String {
    let hall = &cat.hall;
    let mut out = String::with_capacity(6 * 1024);

    // Title and purpose
    masthead(&mut out, cat);
    out.push('\n');
    for line in &cat.terminal.purpose {
        centered(&mut out, CREAM, line);
    }
    out.push('\n');
    rule(&mut out);

    // Scene badges
    badges(
        &mut out,
        &format!("[ {}  {} ]", hall.scene_number, hall.scene_title),
        "[ ◇ EXPLORATION ]",
    );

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
        let colour = wing_colour(wing.id);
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

    hall_commands(&mut out, cat, url);

    let _ = writeln!(out, "\n {MUTED}{}{RESET}", hall.breadcrumb);
    out
}

/// Commands listed in the hall: only paths that really answer.
fn hall_commands(out: &mut String, cat: &MuseumCatalog, url: &str) {
    let _ = writeln!(out, " {BOLD}{GOLD}COMMANDES DISPONIBLES{RESET}");
    command(out, CREAM, url, "/", "Afficher le hall d’entrée");
    for wing in &cat.wings {
        if let Some(first) = cat.first_in_wing(wing.id) {
            let rooms = cat.exhibits_in_wing(wing.id).count();
            command(
                out,
                wing_colour(wing.id),
                url,
                &format!("/exhibit/{}", first.id),
                &format!("Entrer : {} ({rooms} salles)", wing.title),
            );
        }
    }
    command(out, CREAM, url, "/plan", "Ouvrir le plan du musée");
}

// ───────────────────────────────── Room ─────────────────────────────────

fn render_room(cat: &MuseumCatalog, exhibit: &Exhibit, url: &str) -> String {
    let colour = wing_colour(exhibit.wing);
    let mut out = String::with_capacity(6 * 1024);

    masthead(&mut out, cat);
    out.push('\n');
    rule(&mut out);
    badges(
        &mut out,
        &format!("[ {}  {} ]", exhibit.scene_number, exhibit.gallery_name),
        "[ ◇ EXPLORATION ]",
    );
    out.push('\n');

    medallion(&mut out, exhibit);
    plinth(
        &mut out,
        colour,
        &format!("[ {}  {} ]", exhibit.room_number, exhibit.examine_label),
    );
    let _ = writeln!(out, "{MUTED}{}{RESET}", "▔".repeat(WIDTH));

    cartel(&mut out, exhibit, colour);

    rule(&mut out);
    robert_says(&mut out, &cat.hall.robert_role, exhibit);
    rule(&mut out);

    room_commands(&mut out, cat, exhibit, url);

    let prefix = cat
        .wing_info(exhibit.wing)
        .map_or("", |w| &*w.breadcrumb_prefix);
    let _ = writeln!(
        out,
        "\n {MUTED}{prefix}  /  PIÈCE {}{RESET}",
        exhibit.room_number
    );
    out
}

/// Fiction is drawn with dotted strokes, history with solid ones.
fn stroke(text: &str, fiction: bool) -> String {
    text.chars()
        .map(|c| match (fiction, c) {
            (true, '─') => '╌',
            (true, '│') => '╎',
            _ => c,
        })
        .collect()
}

/// The oval holding the year and the theme. It stands in for the SVG artwork
/// that the web version shows at the same place.
fn medallion(out: &mut String, exhibit: &Exhibit) {
    let fiction = exhibit.is_prospective();
    let margin = " ".repeat((WIDTH - OVAL_WIDTH) / 2);
    let year = exhibit.year.to_string();
    let seal = if fiction {
        " PROSPECTIVE · FICTION "
    } else {
        ""
    };

    for (row, &(indent, left, inner, fill, right)) in OVAL.iter().enumerate() {
        let (style, text) = match row {
            4 => (TITLE, year.as_str()),
            5 => (MUTED, &*exhibit.category),
            6 => (FICTION, seal),
            _ => ("", ""),
        };
        let text: String = text.chars().take(inner).collect();
        let free = inner - text.chars().count();
        let body = if text.is_empty() {
            stroke(&fill.to_string().repeat(inner), fiction)
        } else {
            format!(
                "{}{style}{text}{RESET}{GOLD}{}",
                " ".repeat(free / 2),
                " ".repeat(free - free / 2)
            )
        };
        let _ = writeln!(
            out,
            "{margin}{GOLD}{}{}{body}{GOLD}{}{RESET}",
            " ".repeat(indent),
            stroke(left, fiction),
            stroke(right, fiction),
        );
    }
}

/// The plinth, with the room plaque on its front.
fn plinth(out: &mut String, colour: &str, label: &str) {
    let margin = " ".repeat((WIDTH - PLINTH_WIDTH) / 2);
    let inner = PLINTH_WIDTH - 2;
    let _ = writeln!(out, "{margin}{colour}▗{}▖{RESET}", "▄".repeat(inner));
    let _ = writeln!(
        out,
        "{margin}{colour}▐{RESET}{TITLE}{}{RESET}{colour}▌{RESET}",
        centre(label, inner)
    );
    let _ = writeln!(out, "{margin}{colour}▝{}▘{RESET}", "▀".repeat(inner));
}

/// Cartel (eyebrow, title, summary) and the details revealed by "examine".
fn cartel(out: &mut String, exhibit: &Exhibit, colour: &str) {
    let left = format!(
        "PIÈCE {}  /  {}",
        exhibit.room_number, exhibit.section_subtitle
    );
    let right = format!("{}  ·  {}", exhibit.year, exhibit.category);
    let gap = WIDTH
        .saturating_sub(left.chars().count() + right.chars().count() + 2)
        .max(1);
    let _ = writeln!(
        out,
        " {HEADING}{left}{RESET}{:gap$}{MUTED}{right}{RESET}",
        ""
    );

    if exhibit.is_prospective() {
        let _ = writeln!(out, " {FICTION} PROSPECTIVE · FICTION {RESET}");
        for line in wrap(
            "Récit prospectif (2027 – 2046) : projection de fiction scientifique basée sur les recherches actuelles.",
            WIDTH - 2,
        ) {
            let _ = writeln!(out, " {MUTED}{line}{RESET}");
        }
    }

    let _ = writeln!(out, " {TITLE}{}{RESET}", exhibit.title);
    for line in wrap(&exhibit.summary, WIDTH - 2) {
        let _ = writeln!(out, " {CREAM}{line}{RESET}");
    }

    let _ = writeln!(
        out,
        "\n {HEADING}{}{RESET}",
        exhibit.examine_label.to_uppercase()
    );
    for point in &exhibit.details {
        for (i, line) in wrap(point, WIDTH - 6).iter().enumerate() {
            let bullet = if i == 0 { "•" } else { " " };
            let _ = writeln!(out, "  {colour}{bullet}{RESET} {CREAM}{line}{RESET}");
        }
    }
    out.push('\n');
}

/// Robert tells the room's prompt and story. No click in a terminal: he says it all.
fn robert_says(out: &mut String, role: &str, exhibit: &Exhibit) {
    let mut lines: Vec<(&str, String)> = vec![(HEADING, role.to_owned())];
    lines.extend(
        wrap(&exhibit.robert_prompt, ROBERT_TEXT)
            .into_iter()
            .map(|line| (TITLE, line)),
    );
    lines.extend(
        wrap(&exhibit.robert_story, ROBERT_TEXT)
            .into_iter()
            .map(|line| (CREAM, line)),
    );
    for (i, (style, line)) in lines.iter().enumerate() {
        let face = ROBERT_FACE.get(i).copied().unwrap_or_default();
        let _ = writeln!(out, " {CREAM}{face:7}{RESET}  {style}{line}{RESET}");
    }
}

/// Previous / next room, back to the hall, and the museum map.
fn room_commands(out: &mut String, cat: &MuseumCatalog, exhibit: &Exhibit, url: &str) {
    let (prev, next) = cat.neighbors(exhibit);
    let _ = writeln!(out, " {BOLD}{GOLD}NAVIGATION{RESET}");
    if let Some(target) = next.and_then(|id| cat.exhibit_by_id(id)) {
        step(out, url, "Salle suivante →", target);
    }
    if let Some(target) = prev.and_then(|id| cat.exhibit_by_id(id)) {
        step(out, url, "← Salle précédente", target);
    }
    command(out, CREAM, url, "/", "Retour au hall d’entrée");
    command(
        out,
        CREAM,
        url,
        "/plan",
        "Plan du musée : toutes les salles",
    );
}

/// A command leading to a neighbouring room.
fn step(out: &mut String, url: &str, direction: &str, target: &Exhibit) {
    let label = clip(
        &format!("{direction} {} · {}", target.room_number, target.title),
        WIDTH - 7,
    );
    command(
        out,
        wing_colour(target.wing),
        url,
        &format!("/exhibit/{}", target.id),
        &label,
    );
}

// ───────────────────────────────── Plan ─────────────────────────────────

fn render_plan(cat: &MuseumCatalog, url: &str) -> String {
    let mut out = String::with_capacity(8 * 1024);

    masthead(&mut out, cat);
    out.push('\n');
    centered(
        &mut out,
        &format!("{BOLD}{GOLD}"),
        "PLAN DU MUSÉE · NAVIGATION RAPIDE",
    );
    out.push('\n');
    rule(&mut out);

    let _ = writeln!(
        out,
        " {BOLD}{CREAM}01 · {}{RESET}{MUTED}  ·  ACCUEIL{RESET}",
        cat.hall.minimap_label
    );
    command(&mut out, CREAM, url, "/", "Revenir au hall d’entrée");
    command(
        &mut out,
        CREAM,
        url,
        "/exhibit/IDENTIFIANT",
        "Entrer dans une salle : son identifiant est affiché sous son nom",
    );

    for wing in &cat.wings {
        let colour = wing_colour(wing.id);
        let rooms = cat.exhibits_in_wing(wing.id).count();
        let _ = writeln!(
            out,
            "\n {BOLD}{colour}{} · {}{RESET}{MUTED}  ·  {rooms} salles{RESET}",
            wing.number,
            wing.title.to_uppercase()
        );
        for exhibit in cat.exhibits_in_wing(wing.id) {
            plan_row(&mut out, exhibit, colour);
        }
    }

    let _ = writeln!(out, "\n {MUTED}ACCUEIL  /  PLAN DU MUSÉE{RESET}");
    out
}

/// One room of the map: number, title and year on a line, its identifier below.
fn plan_row(out: &mut String, exhibit: &Exhibit, colour: &str) {
    let fiction = exhibit.is_prospective();
    let meta = if fiction {
        format!("{} · FICTION", exhibit.year)
    } else {
        exhibit.year.to_string()
    };
    let meta_style = if fiction { GOLD } else { MUTED };
    let prefix = format!("Pièce {}  ", exhibit.room_number);
    let used = prefix.chars().count() + meta.chars().count();
    let title = clip(&exhibit.title, WIDTH.saturating_sub(used + 3));
    let gap = (WIDTH - 2)
        .saturating_sub(used + title.chars().count())
        .max(1);
    let _ = writeln!(
        out,
        " {colour}{prefix}{RESET}{CREAM}{title}{RESET}{:gap$}{meta_style}{meta}{RESET}",
        ""
    );
    let _ = writeln!(out, "   {MUTED}/exhibit/{}{RESET}", exhibit.id);
}

// ──────────────────────────────── Not found ───────────────────────────────

/// Unknown room. The requested identifier is deliberately not echoed back.
fn render_not_found(url: &str) -> String {
    let mut out = String::with_capacity(512);
    let _ = writeln!(
        out,
        "\n {BOLD}{TERRA}Salle introuvable.{RESET}\n {CREAM}Ce couloir ne mène à aucune salle du musée.{RESET}\n"
    );
    let _ = writeln!(out, " {BOLD}{GOLD}COMMANDES DISPONIBLES{RESET}");
    command(&mut out, CREAM, url, "/plan", "Voir toutes les salles");
    command(&mut out, CREAM, url, "/", "Retour au hall d’entrée");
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

    /// Longest base URL for which even the longest room command fits in `WIDTH`.
    fn widest_url() -> String {
        let longest_id = catalog()
            .exhibits
            .iter()
            .map(|e| e.id.chars().count())
            .max()
            .unwrap_or_default();
        // "   curl -sL " + url + "/exhibit/" + id
        let url_len = WIDTH
            .saturating_sub(12 + "/exhibit/".len() + longest_id)
            .min(MAX_URL);
        format!(
            "https://{}",
            "a".repeat(url_len.saturating_sub("https://".len()))
        )
    }

    fn all_screens(url: &str) -> Vec<String> {
        let cat = catalog();
        let mut screens = vec![
            render_hall(cat, url),
            render_plan(cat, url),
            render_not_found(url),
        ];
        screens.extend(cat.exhibits.iter().map(|e| render_room(cat, e, url)));
        screens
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
    fn paths_map_to_screens() {
        assert_eq!(parse("/"), Some(Screen::Hall));
        assert_eq!(parse("/plan"), Some(Screen::Plan));
        assert_eq!(parse("/plan/"), Some(Screen::Plan));
        assert_eq!(
            parse("/exhibit/trou-noir-2019"),
            Some(Screen::Exhibit("trou-noir-2019"))
        );
        assert_eq!(parse("/exhibit/"), None);
        assert_eq!(parse("/exhibit/a/b"), None);
        assert_eq!(parse("/assets/app.js"), None);
        assert_eq!(parse("/api/echo"), None);
    }

    #[test]
    fn every_screen_fits_80_columns() {
        for screen in all_screens(&widest_url()) {
            for line in screen.lines().map(visible) {
                assert!(line.chars().count() <= WIDTH, "too wide: {line}");
            }
        }
    }

    #[test]
    fn screens_contain_no_html_tags() {
        for screen in all_screens("http://127.0.0.1:8080") {
            assert!(!visible(&screen).contains('<'), "tag-like text in screen");
        }
    }

    #[test]
    fn art_rows_have_fixed_width() {
        assert!(DOOR.iter().all(|l| l.chars().count() == 28));
        assert!(ROBERT.iter().all(|l| l.chars().count() == 18));
        assert!(ROBERT_FACE.iter().all(|l| l.chars().count() == 7));
        for (indent, left, inner, _, right) in OVAL {
            let width = 2 * indent + left.chars().count() + inner + right.chars().count();
            assert_eq!(width, OVAL_WIDTH, "oval row {left}");
        }
    }

    #[test]
    fn public_url_is_configurable_and_sanitised() {
        assert!(is_valid_url(DEFAULT_PUBLIC_URL));
        assert_eq!(resolve_public_url(None), DEFAULT_PUBLIC_URL);
        assert_eq!(
            resolve_public_url(Some(" https://musee.example.org/ ")),
            "https://musee.example.org"
        );
        assert_eq!(
            resolve_public_url(Some("http://localhost:3000")),
            "http://localhost:3000"
        );
        for bad in [
            "",
            "https://",
            "musee.example.org",
            "http://a b;rm",
            "ftp://x",
        ] {
            assert_eq!(resolve_public_url(Some(bad)), DEFAULT_PUBLIC_URL, "{bad}");
        }
    }

    #[test]
    fn unknown_room_is_a_404_without_echo() {
        let (status, body) = render(Screen::Exhibit("zzz-unknown"), "http://x");
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(!body.contains("zzz-unknown"));
    }

    #[test]
    fn fiction_is_labelled_only_on_prospective_rooms() {
        let cat = catalog();
        for exhibit in &cat.exhibits {
            let screen = visible(&render_room(cat, exhibit, "http://x"));
            assert_eq!(
                screen.contains("PROSPECTIVE · FICTION"),
                exhibit.is_prospective(),
                "fiction label of {}",
                exhibit.id
            );
        }
    }

    #[test]
    fn rooms_link_to_their_neighbours() {
        let cat = catalog();
        for exhibit in &cat.exhibits {
            let screen = visible(&render_room(cat, exhibit, "http://x"));
            let (prev, next) = cat.neighbors(exhibit);
            for id in prev.into_iter().chain(next) {
                assert!(
                    screen.contains(&format!("/exhibit/{id}")),
                    "{} must link to {id}",
                    exhibit.id
                );
            }
        }
    }
}
