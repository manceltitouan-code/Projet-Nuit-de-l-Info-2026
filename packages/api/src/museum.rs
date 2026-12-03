//! Modular, data-driven museum domain model and static catalog.
//!
//! To add a new event/exhibit to the museum, append an entry to
//! `packages/api/data/museum.json` — no UI code changes required.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Year boundary separating historical events (2006–2026) from prospective fiction (2027–2046).
pub const PROSPECTIVE_START_YEAR: u16 = 2027;

/// Embedded museum catalog JSON (bundled at compile time for zero runtime disk/network I/O).
const CATALOG_JSON: &str = include_str!("../data/museum.json");

static CATALOG: OnceLock<MuseumCatalog> = OnceLock::new();

/// Returns a `&'static` reference to the parsed museum catalog.
/// Parsed once and shared without cloning across web, desktop, and server views.
#[expect(
    clippy::expect_used,
    reason = "catalog is embedded at compile time and validated by a unit test"
)]
pub fn catalog() -> &'static MuseumCatalog {
    CATALOG.get_or_init(|| {
        serde_json::from_str(CATALOG_JSON).expect("embedded museum.json must be valid JSON")
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WingKind {
    Permanent,
    Temporary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Era {
    /// 2006–2026: real historical events.
    Past,
    /// 2027–2046: prospective / fiction (must be visibly labeled).
    Prospective,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HallContent {
    pub scene_number: String,
    pub scene_title: String,
    pub breadcrumb: String,
    pub wings_heading: String,
    pub minimap_label: String,
    pub robert_role: String,
    pub robert_greeting: String,
    pub robert_cta: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WingInfo {
    pub id: WingKind,
    pub number: String,
    pub title: String,
    pub minimap_label: String,
    pub breadcrumb_prefix: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exhibit {
    pub id: String,
    pub wing: WingKind,
    pub room_number: String,
    pub scene_number: String,
    pub gallery_name: String,
    pub section_subtitle: String,
    pub year: u16,
    pub category: String,
    pub title: String,
    pub summary: String,
    pub examine_label: String,
    pub details: Vec<String>,
    pub robert_prompt: String,
    pub robert_story: String,
    pub scene_key: String,
    pub artifact_key: String,
}

impl Exhibit {
    /// Automatically classifies the exhibit as Past (2006–2026) or Prospective (2027–2046).
    #[inline]
    pub const fn era(&self) -> Era {
        if self.year >= PROSPECTIVE_START_YEAR {
            Era::Prospective
        } else {
            Era::Past
        }
    }

    #[inline]
    pub const fn is_prospective(&self) -> bool {
        matches!(self.era(), Era::Prospective)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MuseumCatalog {
    pub museum_name: String,
    pub period_label: String,
    pub hall: HallContent,
    pub wings: Vec<WingInfo>,
    pub exhibits: Vec<Exhibit>,
}

impl MuseumCatalog {
    pub fn wing_info(&self, wing: WingKind) -> Option<&WingInfo> {
        self.wings.iter().find(|w| w.id == wing)
    }

    pub fn exhibit_by_id(&self, id: &str) -> Option<&Exhibit> {
        self.exhibits.iter().find(|e| e.id == id)
    }

    pub fn exhibits_in_wing(&self, wing: WingKind) -> impl Iterator<Item = &Exhibit> {
        self.exhibits.iter().filter(move |e| e.wing == wing)
    }

    pub fn first_in_wing(&self, wing: WingKind) -> Option<&Exhibit> {
        self.exhibits_in_wing(wing).next()
    }

    /// Returns `(previous, next)` exhibit IDs within the same wing for room navigation.
    pub fn neighbors<'a>(&'a self, exhibit: &Exhibit) -> (Option<&'a str>, Option<&'a str>) {
        let mut prev: Option<&'a str> = None;
        let mut iter = self.exhibits.iter().filter(|e| e.wing == exhibit.wing);
        while let Some(item) = iter.next() {
            if item.id == exhibit.id {
                let next = iter.next().map(|e| e.id.as_str());
                return (prev, next);
            }
            prev = Some(item.id.as_str());
        }
        (None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(clippy::assert_is_empty, reason = "readable emptiness check")]
    fn catalog_loads_and_classifies_eras() {
        let cat = catalog();
        assert!(!cat.exhibits.is_empty());

        let jwst = cat.exhibit_by_id("james-webb").expect("james-webb exhibit");
        assert_eq!(jwst.era(), Era::Past);
        assert_eq!(jwst.wing, WingKind::Permanent);

        let future = cat
            .exhibit_by_id("fusion-propre-2038")
            .expect("prospective exhibit");
        assert_eq!(future.era(), Era::Prospective);
        assert!(future.is_prospective());
    }

    #[test]
    fn catalog_is_consistent() {
        use std::collections::HashSet;

        let cat = catalog();
        let mut ids = HashSet::new();
        for e in &cat.exhibits {
            assert!(ids.insert(e.id.as_str()), "duplicate exhibit id: {}", e.id);
            assert!(
                (2006..=2046).contains(&e.year),
                "year out of range for {}: {}",
                e.id,
                e.year
            );
            assert!(!e.details.is_empty(), "no details for {}", e.id);
            assert!(cat.wing_info(e.wing).is_some(), "unknown wing for {}", e.id);
        }
    }

    #[test]
    fn neighbors_are_consistent_within_wing() {
        let cat = catalog();
        for wing in [WingKind::Permanent, WingKind::Temporary] {
            let ids: Vec<&str> = cat.exhibits_in_wing(wing).map(|e| e.id.as_str()).collect();
            for (i, e) in cat.exhibits_in_wing(wing).enumerate() {
                let (prev, next) = cat.neighbors(e);
                assert_eq!(prev, i.checked_sub(1).map(|j| ids[j]), "prev of {}", e.id);
                assert_eq!(next, ids.get(i + 1).copied(), "next of {}", e.id);
            }
        }
    }
}
