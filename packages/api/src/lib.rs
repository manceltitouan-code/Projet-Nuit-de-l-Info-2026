//! This crate contains shared museum domain types, catalog data, and fullstack server functions.

pub mod museum;

pub use museum::{catalog, Era, Exhibit, HallContent, MuseumCatalog, WingInfo, WingKind};
