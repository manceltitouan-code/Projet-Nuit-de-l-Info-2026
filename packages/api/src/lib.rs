//! This crate contains shared museum domain types, catalog data, and fullstack server functions.

pub mod museum;

use dioxus::prelude::*;
pub use museum::{catalog, Era, Exhibit, HallContent, MuseumCatalog, WingInfo, WingKind};

/// Echo the user input on the server.
#[post("/api/echo")]
pub async fn echo(input: String) -> Result<String, ServerFnError> {
    Ok(input)
}
