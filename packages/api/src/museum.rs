//! Modular, data-driven museum domain model and compile-time static catalog.
//!
//! To add a new event/exhibit to the museum, append an entry to
//! `packages/api/data/museum.json` — `build.rs` compiles it into read-only
//! `&'static` data in `.rodata` with zero runtime parsing and zero heap
//! allocations across web (WASM), desktop, and server targets.

use serde::Serialize;

use crate::i18n::Lang;

/// Year boundary separating historical events (2006–2026) from prospective fiction (2027–2046).
pub const PROSPECTIVE_START_YEAR: u16 = 2027;

include!(concat!(env!("OUT_DIR"), "/catalog_data.rs"));

/// Returns the catalog for `lang`: compile-time static, zero allocation.
#[inline]
pub const fn catalog_for(lang: Lang) -> &'static MuseumCatalog {
    match lang {
        Lang::Fr => &CATALOG_FR,
        Lang::En => &CATALOG_EN,
    }
}

/// French catalog (default language; used by tests and the terminal client).
#[inline]
pub const fn catalog() -> &'static MuseumCatalog {
    &CATALOG_FR
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HallContent {
    pub scene_number: &'static str,
    pub scene_title: &'static str,
    pub breadcrumb: &'static str,
    pub wings_heading: &'static str,
    pub minimap_label: &'static str,
    pub robert_role: &'static str,
    pub robert_greeting: &'static str,
    pub robert_cta: &'static str,
}

/// Texts that only make sense in the terminal (`curl`) version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TerminalContent {
    /// Purpose of the app, one entry per printed line.
    pub purpose: &'static [&'static str],
    pub robert_greeting: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WingInfo {
    pub id: WingKind,
    pub number: &'static str,
    pub title: &'static str,
    pub minimap_label: &'static str,
    pub breadcrumb_prefix: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Exhibit {
    pub id: &'static str,
    pub wing: WingKind,
    pub room_number: &'static str,
    pub scene_number: &'static str,
    pub gallery_name: &'static str,
    pub section_subtitle: &'static str,
    pub year: u16,
    pub category: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub examine_label: &'static str,
    pub details: &'static [&'static str],
    pub robert_prompt: &'static str,
    pub robert_story: &'static str,
    pub scene_key: &'static str,
    pub artifact_key: &'static str,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MuseumCatalog {
    pub museum_name: &'static str,
    pub period_label: &'static str,
    pub hall: HallContent,
    pub terminal: TerminalContent,
    pub wings: &'static [WingInfo],
    pub exhibits: &'static [Exhibit],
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
    pub fn neighbors(&self, exhibit: &Exhibit) -> (Option<&'static str>, Option<&'static str>) {
        let mut prev: Option<&'static str> = None;
        let mut iter = self.exhibits.iter().filter(|e| e.wing == exhibit.wing);
        while let Some(item) = iter.next() {
            if item.id == exhibit.id {
                let next = iter.next().map(|e| e.id);
                return (prev, next);
            }
            prev = Some(item.id);
        }
        (None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_and_classifies_eras() {
        let cat = catalog();
        assert_ne!(cat.exhibits, []);

        for e in cat.exhibits {
            let expected = if e.year >= PROSPECTIVE_START_YEAR {
                Era::Prospective
            } else {
                Era::Past
            };
            assert_eq!(e.era(), expected, "era of {}", e.id);
            assert_eq!(
                e.is_prospective(),
                expected == Era::Prospective,
                "is_prospective of {}",
                e.id
            );
        }

        assert!(
            cat.exhibits.iter().any(|e| e.era() == Era::Past),
            "catalog has no past exhibit"
        );
        assert!(
            cat.exhibits.iter().any(Exhibit::is_prospective),
            "catalog has no prospective exhibit (2027+)"
        );
    }

    #[test]
    fn catalog_is_consistent() {
        use std::collections::HashSet;

        let cat = catalog();
        let mut ids = HashSet::new();
        for e in cat.exhibits {
            assert!(ids.insert(e.id), "duplicate exhibit id: {}", e.id);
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
            let ids: Vec<&str> = cat.exhibits_in_wing(wing).map(|e| e.id).collect();
            for (i, e) in cat.exhibits_in_wing(wing).enumerate() {
                let (prev, next) = cat.neighbors(e);
                assert_eq!(prev, i.checked_sub(1).map(|j| ids[j]), "prev of {}", e.id);
                assert_eq!(next, ids.get(i + 1).copied(), "next of {}", e.id);
            }
        }
    }

    #[test]
    fn translations_match_structure() {
        let fr = catalog_for(Lang::Fr);
        let en = catalog_for(Lang::En);

        assert_eq!(fr.wings.len(), en.wings.len());
        assert_eq!(
            fr.terminal.purpose.len(),
            en.terminal.purpose.len(),
            "terminal purpose lines"
        );
        for (a, b) in fr.wings.iter().zip(en.wings) {
            assert_eq!(a.id, b.id);
            assert_eq!(a.number, b.number);
        }

        assert_eq!(fr.exhibits.len(), en.exhibits.len());
        for (a, b) in fr.exhibits.iter().zip(en.exhibits) {
            assert_eq!(a.id, b.id, "id order");
            assert_eq!(a.wing, b.wing, "wing of {}", a.id);
            assert_eq!(a.room_number, b.room_number, "room of {}", a.id);
            assert_eq!(a.scene_number, b.scene_number, "scene of {}", a.id);
            assert_eq!(a.gallery_name, b.gallery_name, "gallery of {}", a.id);
            assert_eq!(a.year, b.year, "year of {}", a.id);
            assert_eq!(a.scene_key, b.scene_key, "scene_key of {}", a.id);
            assert_eq!(a.artifact_key, b.artifact_key, "artifact_key of {}", a.id);
            assert_eq!(a.details.len(), b.details.len(), "details of {}", a.id);
            assert!(
                !b.title.is_empty() && !b.summary.is_empty(),
                "empty EN text for {}",
                a.id
            );
        }
    }
}
