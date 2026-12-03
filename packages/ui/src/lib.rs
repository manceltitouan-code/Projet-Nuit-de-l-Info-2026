//! This crate contains all shared UI for the workspace.

mod app;
pub mod museum;

pub use app::{App, Route};
pub use museum::{HallView, MinimapLocation, MuseumMinimap, MuseumShell, RobertBar, RoomView};
