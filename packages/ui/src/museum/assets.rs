//! Centralized Dioxus `Asset` definitions for the museum's vector artwork and icons.
//!
//! All assets are bundled locally (zero remote URLs) and loaded lazily per view.

use dioxus::prelude::*;

pub const MUSEUM_CSS: Asset = asset!("/assets/styling/museum.css");

// Shared UI icons
pub const ICON_BACK_MUTED: Asset = asset!("/assets/museum/icons/back_muted.svg");
pub const ICON_BACK: Asset = asset!("/assets/museum/icons/back.svg");
pub const ICON_EMBLEM: Asset = asset!("/assets/museum/icons/emblem.svg");
pub const ICON_MAP: Asset = asset!("/assets/museum/icons/map.svg");
pub const ICON_AUDIO: Asset = asset!("/assets/museum/icons/audio.svg");
pub const ICON_EXPLORE_DIAMOND: Asset = asset!("/assets/museum/icons/explore_diamond.svg");
pub const ICON_DOOR_ACTIVE: Asset = asset!("/assets/museum/icons/door_active.svg");
pub const ICON_DOOR_IDLE: Asset = asset!("/assets/museum/icons/door_idle.svg");
pub const ICON_EYE: Asset = asset!("/assets/museum/icons/eye.svg");
pub const ICON_ROBERT_MASCOT: Asset = asset!("/assets/museum/icons/robert_mascot.svg");
pub const ICON_CHAT: Asset = asset!("/assets/museum/icons/chat.svg");
pub const ICON_MAP_SMALL: Asset = asset!("/assets/museum/icons/map_small.svg");
pub const ICON_ROBERT_AVATAR: Asset = asset!("/assets/museum/icons/robert_avatar.svg");
pub const ICON_CLOSE: Asset = asset!("/assets/museum/icons/close.svg");
pub const ICON_TOUR_ARROW: Asset = asset!("/assets/museum/icons/tour_arrow.svg");
pub const ICON_PREV: Asset = asset!("/assets/museum/icons/prev.svg");
pub const ICON_NEXT: Asset = asset!("/assets/museum/icons/next.svg");
pub const ICON_LISTEN: Asset = asset!("/assets/museum/icons/listen.svg");

// Minimaps
pub const MINIMAP_HALL: Asset = asset!("/assets/museum/minimap/hall.svg");
pub const MINIMAP_PERMANENT: Asset = asset!("/assets/museum/minimap/permanent.svg");

// Hall architectural vector layers
pub const HALL_FRAME: Asset = asset!("/assets/museum/hall/frame.svg");
pub const HALL_LEFT_DOOR: Asset = asset!("/assets/museum/hall/left_door.svg");
pub const HALL_RIGHT_DOOR: Asset = asset!("/assets/museum/hall/right_door.svg");
pub const HALL_PILASTERS: Asset = asset!("/assets/museum/hall/pilasters.svg");
pub const HALL_INLAID_FLOOR: Asset = asset!("/assets/museum/hall/inlaid_floor.svg");
pub const HALL_LEFT_BENCH: Asset = asset!("/assets/museum/hall/left_bench.svg");
pub const HALL_RIGHT_PLANTER: Asset = asset!("/assets/museum/hall/right_planter.svg");
pub const HALL_WALL_ACCENTS: Asset = asset!("/assets/museum/hall/wall_accents.svg");

// Space Gallery architectural vector layers
pub const SPACE_FRAME: Asset = asset!("/assets/museum/scenes/space_gallery/frame.svg");
pub const SPACE_CENTRAL_ALCOVE: Asset =
    asset!("/assets/museum/scenes/space_gallery/central_alcove.svg");
pub const SPACE_ORRERY: Asset = asset!("/assets/museum/scenes/space_gallery/orrery_chart.svg");
pub const SPACE_LEFT_NICHE: Asset = asset!("/assets/museum/scenes/space_gallery/left_niche.svg");
pub const SPACE_RIGHT_NICHE: Asset = asset!("/assets/museum/scenes/space_gallery/right_niche.svg");
pub const SPACE_LEFT_PILASTER: Asset =
    asset!("/assets/museum/scenes/space_gallery/left_pilaster.svg");
pub const SPACE_RIGHT_PILASTER: Asset =
    asset!("/assets/museum/scenes/space_gallery/right_pilaster.svg");
pub const SPACE_OUTER_TRIM: Asset =
    asset!("/assets/museum/scenes/space_gallery/outer_wall_trim.svg");
pub const SPACE_INLAID_FLOOR: Asset =
    asset!("/assets/museum/scenes/space_gallery/inlaid_floor.svg");
pub const SPACE_PLINTH: Asset = asset!("/assets/museum/scenes/space_gallery/plinth.svg");

// James-Webb Space Telescope artifact layers
pub const JWST_SUNSHIELD: Asset = asset!("/assets/museum/artifacts/james_webb/sunshield.svg");
pub const JWST_PLATFORM: Asset =
    asset!("/assets/museum/artifacts/james_webb/instrument_platform.svg");
pub const JWST_PRIMARY_MIRROR: Asset =
    asset!("/assets/museum/artifacts/james_webb/primary_mirror.svg");
pub const JWST_SECONDARY_SUPPORT: Asset =
    asset!("/assets/museum/artifacts/james_webb/secondary_mirror_support.svg");
