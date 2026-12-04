//! Compile-time generator for the static zero-copy museum catalog.
//!
//! Reads `data/museum.json` at build time and emits `$OUT_DIR/catalog_data.rs`
//! containing `static CATALOG: MuseumCatalog` backed exclusively by `&'static str`
//! and `&'static [...]` slices in `.rodata` — zero runtime JSON parsing and zero
//! heap allocations on server, WASM, and desktop targets.

use serde::Deserialize;
use std::env;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write as _};
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum WingKind {
    Permanent,
    Temporary,
}

impl WingKind {
    const fn as_rust_expr(&self) -> &'static str {
        match self {
            Self::Permanent => "WingKind::Permanent",
            Self::Temporary => "WingKind::Temporary",
        }
    }
}

#[derive(Deserialize)]
struct HallContent {
    scene_number: String,
    scene_title: String,
    breadcrumb: String,
    wings_heading: String,
    minimap_label: String,
    robert_role: String,
    robert_greeting: String,
    robert_cta: String,
}

#[derive(Deserialize)]
struct TerminalContent {
    purpose: Vec<String>,
    robert_greeting: String,
}

#[derive(Deserialize)]
struct WingInfo {
    id: WingKind,
    number: String,
    title: String,
    minimap_label: String,
    breadcrumb_prefix: String,
    description: String,
}

#[derive(Deserialize)]
struct Exhibit {
    id: String,
    wing: WingKind,
    room_number: String,
    scene_number: String,
    gallery_name: String,
    section_subtitle: String,
    year: u16,
    category: String,
    title: String,
    summary: String,
    examine_label: String,
    details: Vec<String>,
    robert_prompt: String,
    robert_story: String,
    scene_key: String,
    artifact_key: String,
}

#[derive(Deserialize)]
struct MuseumCatalog {
    museum_name: String,
    period_label: String,
    hall: HallContent,
    terminal: TerminalContent,
    wings: Vec<WingInfo>,
    exhibits: Vec<Exhibit>,
}

fn main() -> Result<(), Box<dyn Error>> {
    writeln!(io::stdout(), "cargo:rerun-if-changed=data/museum.json")?;

    let raw = fs::read_to_string("data/museum.json")?;
    let cat: MuseumCatalog = serde_json::from_str(&raw)?;

    let mut out = String::with_capacity(raw.len() + 2048);
    out.push_str("static CATALOG: MuseumCatalog = MuseumCatalog {\n");
    writeln!(out, "    museum_name: {:?},", cat.museum_name)?;
    writeln!(out, "    period_label: {:?},", cat.period_label)?;

    out.push_str("    hall: HallContent {\n");
    writeln!(out, "        scene_number: {:?},", cat.hall.scene_number)?;
    writeln!(out, "        scene_title: {:?},", cat.hall.scene_title)?;
    writeln!(out, "        breadcrumb: {:?},", cat.hall.breadcrumb)?;
    writeln!(out, "        wings_heading: {:?},", cat.hall.wings_heading)?;
    writeln!(out, "        minimap_label: {:?},", cat.hall.minimap_label)?;
    writeln!(out, "        robert_role: {:?},", cat.hall.robert_role)?;
    writeln!(
        out,
        "        robert_greeting: {:?},",
        cat.hall.robert_greeting
    )?;
    writeln!(out, "        robert_cta: {:?},", cat.hall.robert_cta)?;
    out.push_str("    },\n");

    out.push_str("    terminal: TerminalContent {\n");
    out.push_str("        purpose: &[\n");
    for line in &cat.terminal.purpose {
        writeln!(out, "            {line:?},")?;
    }
    out.push_str("        ],\n");
    writeln!(
        out,
        "        robert_greeting: {:?},",
        cat.terminal.robert_greeting
    )?;
    out.push_str("    },\n");

    out.push_str("    wings: &[\n");
    for w in &cat.wings {
        out.push_str("        WingInfo {\n");
        writeln!(out, "            id: {},", w.id.as_rust_expr())?;
        writeln!(out, "            number: {:?},", w.number)?;
        writeln!(out, "            title: {:?},", w.title)?;
        writeln!(out, "            minimap_label: {:?},", w.minimap_label)?;
        writeln!(
            out,
            "            breadcrumb_prefix: {:?},",
            w.breadcrumb_prefix
        )?;
        writeln!(out, "            description: {:?},", w.description)?;
        out.push_str("        },\n");
    }
    out.push_str("    ],\n");

    out.push_str("    exhibits: &[\n");
    for e in &cat.exhibits {
        out.push_str("        Exhibit {\n");
        writeln!(out, "            id: {:?},", e.id)?;
        writeln!(out, "            wing: {},", e.wing.as_rust_expr())?;
        writeln!(out, "            room_number: {:?},", e.room_number)?;
        writeln!(out, "            scene_number: {:?},", e.scene_number)?;
        writeln!(out, "            gallery_name: {:?},", e.gallery_name)?;
        writeln!(
            out,
            "            section_subtitle: {:?},",
            e.section_subtitle
        )?;
        writeln!(out, "            year: {},", e.year)?;
        writeln!(out, "            category: {:?},", e.category)?;
        writeln!(out, "            title: {:?},", e.title)?;
        writeln!(out, "            summary: {:?},", e.summary)?;
        writeln!(out, "            examine_label: {:?},", e.examine_label)?;
        out.push_str("            details: &[\n");
        for d in &e.details {
            writeln!(out, "                {d:?},")?;
        }
        out.push_str("            ],\n");
        writeln!(out, "            robert_prompt: {:?},", e.robert_prompt)?;
        writeln!(out, "            robert_story: {:?},", e.robert_story)?;
        writeln!(out, "            scene_key: {:?},", e.scene_key)?;
        writeln!(out, "            artifact_key: {:?},", e.artifact_key)?;
        out.push_str("        },\n");
    }
    out.push_str("    ],\n");
    out.push_str("};\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(out_dir.join("catalog_data.rs"), out)?;
    Ok(())
}
