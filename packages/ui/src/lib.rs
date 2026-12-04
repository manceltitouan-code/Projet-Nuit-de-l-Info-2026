//! This crate contains all shared UI for the workspace.

mod app;
mod lang;
pub mod museum;
mod quiz;
mod tunnel;

pub use app::{App, Route};
pub use museum::{HallView, MinimapLocation, MuseumMinimap, MuseumShell, RobertBar, RoomView};
