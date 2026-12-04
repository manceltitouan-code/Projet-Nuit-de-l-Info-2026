//! This crate contains shared museum domain types, catalog data, and fullstack server functions.

pub mod i18n;
pub mod museum;
pub mod quiz;
pub mod scoreboard;

pub use i18n::{Lang, Ui};
pub use museum::{
    catalog, catalog_for, Era, Exhibit, HallContent, MuseumCatalog, TerminalContent, WingInfo,
    WingKind,
};
