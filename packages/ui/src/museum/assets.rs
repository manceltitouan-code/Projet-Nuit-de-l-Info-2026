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

// Minimaps
pub const MINIMAP_HALL: Asset = asset!("/assets/museum/minimap/hall.svg");
pub const MINIMAP_PERMANENT: Asset = asset!("/assets/museum/minimap/permanent.svg");
pub const MINIMAP_TEMPORARY: Asset = asset!("/assets/museum/minimap/temporary.svg");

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

// Permanent exhibit artifacts (276x242 vector illustrations)
pub const ARTIFACT_HUMAN_GENOME: Asset = asset!("/assets/museum/artifacts/human_genome.svg");
pub const ARTIFACT_POINCARE_CONJECTURE: Asset =
    asset!("/assets/museum/artifacts/poincare_conjecture.svg");
pub const ARTIFACT_MODERN_SMARTPHONE: Asset =
    asset!("/assets/museum/artifacts/modern_smartphone.svg");
pub const ARTIFACT_REUSABLE_ROCKET: Asset = asset!("/assets/museum/artifacts/reusable_rocket.svg");
pub const ARTIFACT_BLACK_HOLE_M87: Asset = asset!("/assets/museum/artifacts/black_hole_m87.svg");
pub const ARTIFACT_MRNA_VACCINE: Asset = asset!("/assets/museum/artifacts/mrna_vaccine.svg");
pub const ARTIFACT_GENERATIVE_AI: Asset = asset!("/assets/museum/artifacts/generative_ai.svg");
pub const ARTIFACT_FUSION_IGNITION: Asset = asset!("/assets/museum/artifacts/fusion_ignition.svg");
pub const ARTIFACT_AI_AGENTS: Asset = asset!("/assets/museum/artifacts/ai_agents.svg");
pub const ARTIFACT_CANCER_VACCINE: Asset = asset!("/assets/museum/artifacts/cancer_vaccine.svg");
pub const ARTIFACT_MOON_BASE: Asset = asset!("/assets/museum/artifacts/moon_base.svg");
pub const ARTIFACT_DESALINATION: Asset = asset!("/assets/museum/artifacts/desalination.svg");
pub const ARTIFACT_QUANTUM_COMPUTER: Asset =
    asset!("/assets/museum/artifacts/quantum_computer.svg");
pub const ARTIFACT_BIOPRINTED_ORGAN: Asset =
    asset!("/assets/museum/artifacts/bioprinted_organ.svg");
pub const ARTIFACT_FUSION_CORE: Asset = asset!("/assets/museum/artifacts/fusion_core.svg");
pub const ARTIFACT_MARS_MISSION: Asset = asset!("/assets/museum/artifacts/mars_mission.svg");
pub const ARTIFACT_MIND_ANDROID: Asset = asset!("/assets/museum/artifacts/mind_android.svg");
pub const ARTIFACT_AI_TAKEOVER_2046: Asset =
    asset!("/assets/museum/artifacts/ai_takeover_2046.svg");

// Temporary / Expo Insolite exhibit artifacts (276x242 vector illustrations)
pub const ARTIFACT_SOUTIEN_GORGE_MASQUE_2009: Asset =
    asset!("/assets/museum/artifacts/soutien_gorge_masque_2009.svg");
pub const ARTIFACT_CRAVATE_OREILLER: Asset =
    asset!("/assets/museum/artifacts/cravate_oreiller.svg");
pub const ARTIFACT_VENTILATEUR_NOUILLES: Asset =
    asset!("/assets/museum/artifacts/ventilateur_nouilles.svg");
pub const ARTIFACT_CROCS_A_TALONS: Asset = asset!("/assets/museum/artifacts/crocs_a_talons.svg");
pub const ARTIFACT_BROSSE_DENTS_U: Asset = asset!("/assets/museum/artifacts/brosse_dents_u.svg");
pub const ARTIFACT_MASQUE_A_LARMES: Asset = asset!("/assets/museum/artifacts/masque_a_larmes.svg");
pub const ARTIFACT_TRADUCTEUR_CHAT: Asset = asset!("/assets/museum/artifacts/traducteur_chat.svg");
pub const ARTIFACT_MOONWALKERS: Asset = asset!("/assets/museum/artifacts/moonwalkers.svg");
pub const ARTIFACT_CUILLERE_AUTOCORRECT: Asset =
    asset!("/assets/museum/artifacts/cuillere_autocorrect.svg");
pub const ARTIFACT_COUSSIN_ANTI_TOUX: Asset =
    asset!("/assets/museum/artifacts/coussin_anti_toux.svg");
pub const ARTIFACT_BAGUETTES_GPS: Asset = asset!("/assets/museum/artifacts/baguettes_gps.svg");
pub const ARTIFACT_VESTE_HUMEUR: Asset = asset!("/assets/museum/artifacts/veste_humeur.svg");
pub const ARTIFACT_ENREGISTREUR_REVES: Asset =
    asset!("/assets/museum/artifacts/enregistreur_reves.svg");
pub const ARTIFACT_CHAUSSETTES_APPARIEES: Asset =
    asset!("/assets/museum/artifacts/chaussettes_appariees.svg");
pub const ARTIFACT_PILOTE_BAVARDAGE: Asset =
    asset!("/assets/museum/artifacts/pilote_bavardage.svg");
pub const ARTIFACT_GILET_EXPRESSO: Asset = asset!("/assets/museum/artifacts/gilet_expresso.svg");
pub const ARTIFACT_ICE_2028_GRADUATION: Asset =
    asset!("/assets/museum/artifacts/ice_2028_graduation.svg");

/// Resolves a single-layer exhibit SVG asset by its `artifact_key` from `museum.json`.
pub fn artifact_asset(key: &str) -> Option<Asset> {
    match key {
        "human_genome" => Some(ARTIFACT_HUMAN_GENOME),
        "poincare" | "poincare_conjecture" => Some(ARTIFACT_POINCARE_CONJECTURE),
        "smartphone" | "modern_smartphone" => Some(ARTIFACT_MODERN_SMARTPHONE),
        "reusable_rocket" => Some(ARTIFACT_REUSABLE_ROCKET),
        "black_hole" | "black_hole_m87" => Some(ARTIFACT_BLACK_HOLE_M87),
        "mrna_vaccine" => Some(ARTIFACT_MRNA_VACCINE),
        "generative_ai" => Some(ARTIFACT_GENERATIVE_AI),
        "fusion_ignition" => Some(ARTIFACT_FUSION_IGNITION),
        "ai_agents" => Some(ARTIFACT_AI_AGENTS),
        "cancer_vaccine" => Some(ARTIFACT_CANCER_VACCINE),
        "moon_base" => Some(ARTIFACT_MOON_BASE),
        "desalination" => Some(ARTIFACT_DESALINATION),
        "quantum_computer" => Some(ARTIFACT_QUANTUM_COMPUTER),
        "bioprinted_organ" => Some(ARTIFACT_BIOPRINTED_ORGAN),
        "fusion_core" => Some(ARTIFACT_FUSION_CORE),
        "mars_mission" => Some(ARTIFACT_MARS_MISSION),
        "mind_android" => Some(ARTIFACT_MIND_ANDROID),
        "ai_takeover_2046" => Some(ARTIFACT_AI_TAKEOVER_2046),
        "soutien_gorge_masque_2009" => Some(ARTIFACT_SOUTIEN_GORGE_MASQUE_2009),
        "cravate_oreiller" => Some(ARTIFACT_CRAVATE_OREILLER),
        "ventilateur_nouilles" => Some(ARTIFACT_VENTILATEUR_NOUILLES),
        "crocs_a_talons" => Some(ARTIFACT_CROCS_A_TALONS),
        "brosse_dents_u" => Some(ARTIFACT_BROSSE_DENTS_U),
        "masque_a_larmes" => Some(ARTIFACT_MASQUE_A_LARMES),
        "traducteur_chat" => Some(ARTIFACT_TRADUCTEUR_CHAT),
        "moonwalkers" => Some(ARTIFACT_MOONWALKERS),
        "cuillere_autocorrect" => Some(ARTIFACT_CUILLERE_AUTOCORRECT),
        "coussin_anti_toux" => Some(ARTIFACT_COUSSIN_ANTI_TOUX),
        "baguettes_gps" => Some(ARTIFACT_BAGUETTES_GPS),
        "veste_humeur" => Some(ARTIFACT_VESTE_HUMEUR),
        "enregistreur_reves" => Some(ARTIFACT_ENREGISTREUR_REVES),
        "chaussettes_appariees" => Some(ARTIFACT_CHAUSSETTES_APPARIEES),
        "pilote_bavardage" => Some(ARTIFACT_PILOTE_BAVARDAGE),
        "gilet_expresso" => Some(ARTIFACT_GILET_EXPRESSO),
        "ice_2028_graduation" => Some(ARTIFACT_ICE_2028_GRADUATION),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalog_exhibit_has_an_artifact_asset() {
        for exhibit in &api::catalog().exhibits {
            let key = &*exhibit.artifact_key;
            assert!(
                key == "james_webb" || artifact_asset(key).is_some(),
                "missing SVG asset mapping for exhibit `{}` (artifact_key: `{key}`)",
                exhibit.id
            );
        }
    }
}
