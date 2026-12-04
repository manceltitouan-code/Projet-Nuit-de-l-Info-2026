//! This crate contains shared museum domain types, catalog data, and fullstack server functions.

pub mod museum;

use dioxus::prelude::*;
pub use museum::{
    catalog, Era, Exhibit, HallContent, MuseumCatalog, TerminalContent, WingInfo, WingKind,
};

/// Echo the user input on the server.
#[post("/api/echo")]
// Server functions must be `async`, even when the body awaits nothing.
#[allow(clippy::unused_async)]
pub async fn echo(input: String) -> Result<String, ServerFnError> {
    Ok(input)
}
