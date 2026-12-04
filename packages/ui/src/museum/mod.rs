//! Modular museum UI components shared across web and desktop targets.

pub mod assets;
mod hall_view;
mod minimap;
mod robert_bar;
mod room_view;
mod shell;

pub use hall_view::HallView;
pub use minimap::{MinimapLocation, MuseumMinimap};
pub use robert_bar::{RobertBar, RobertCtaKind};
pub use room_view::RoomView;
pub use shell::MuseumShell;
