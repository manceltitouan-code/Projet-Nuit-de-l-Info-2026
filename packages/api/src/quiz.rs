//! Offline family quiz: deterministic question generation from the static catalog.
//! Pure logic (no I/O, no heap allocation) shared by the UI and the terminal client.

use crate::museum::MuseumCatalog;

pub const QUESTIONS_PER_GAME: usize = 5;
pub const MAX_CHOICES: usize = 4;
const MAX_EXHIBITS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// "Real event or fiction?" (2 choices: 0 = real, 1 = fiction).
    Era,
    /// "Which year?" (choices are exhibit indexes, shown as their year).
    Year,
    /// "Find the translation of this title" (choices are exhibit indexes in the other language).
    Title,
}

const KINDS: [Kind; QUESTIONS_PER_GAME] =
    [Kind::Era, Kind::Year, Kind::Title, Kind::Year, Kind::Era];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    pub kind: Kind,
    /// Index of the exhibit the question is about (same index in every language).
    pub exhibit: usize,
    pub choices: [usize; MAX_CHOICES],
    pub count: usize,
    /// Position of the right answer inside `choices`.
    pub answer: usize,
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        let mut rng = Self((seed ^ 0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..4 {
            rng.next();
        }
        rng
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: usize) -> usize {
        let n = u64::try_from(n.max(1)).unwrap_or(1);
        usize::try_from(self.next() % n).unwrap_or(0)
    }
}

fn shuffled(rng: &mut Rng, n: usize) -> [usize; MAX_EXHIBITS] {
    let mut order = [0_usize; MAX_EXHIBITS];
    for (i, slot) in order.iter_mut().enumerate().take(n) {
        *slot = i;
    }
    for i in (1..n).rev() {
        let j = rng.below(i + 1);
        order.swap(i, j);
    }
    order
}

fn year_of(cat: &MuseumCatalog, index: usize) -> u16 {
    cat.exhibits.get(index).map_or(0, |e| e.year)
}

/// Builds question `index` of the game identified by `seed`.
/// Returns `None` if the catalog is too small to build distinct choices.
#[must_use]
pub fn question(cat: &MuseumCatalog, seed: u64, index: usize) -> Option<Question> {
    let n = cat.exhibits.len().min(MAX_EXHIBITS);
    if n < MAX_CHOICES {
        return None;
    }
    let order = shuffled(&mut Rng::new(seed), n);
    let exhibit = *order.get(index % n)?;
    let kind = *KINDS.get(index % KINDS.len())?;
    let salt = u64::try_from(index).unwrap_or(0).wrapping_add(1);
    let mut rng = Rng::new(seed.wrapping_add(salt.wrapping_mul(0x0100_0000_01B3)));

    if kind == Kind::Era {
        let answer = usize::from(cat.exhibits.get(exhibit)?.is_prospective());
        return Some(Question {
            kind,
            exhibit,
            choices: [0, 1, 0, 0],
            count: 2,
            answer,
        });
    }

    let mut choices = [exhibit, 0, 0, 0];
    let mut count = 1;
    for &candidate in shuffled(&mut rng, n).iter().take(n) {
        if count == MAX_CHOICES {
            break;
        }
        if candidate == exhibit {
            continue;
        }
        let clash = kind == Kind::Year
            && choices
                .iter()
                .take(count)
                .any(|&c| year_of(cat, c) == year_of(cat, candidate));
        if !clash {
            choices[count] = candidate;
            count += 1;
        }
    }
    if count < MAX_CHOICES {
        return None;
    }
    let answer = rng.below(MAX_CHOICES);
    choices.swap(0, answer);
    Some(Question {
        kind,
        exhibit,
        choices,
        count,
        answer,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog_for, Lang};

    #[test]
    fn questions_are_well_formed() {
        for lang in [Lang::Fr, Lang::En] {
            let cat = catalog_for(lang);
            for seed in 0..300_u64 {
                let mut seen = [usize::MAX; QUESTIONS_PER_GAME];
                for (i, slot) in seen.iter_mut().enumerate() {
                    let q = question(cat, seed, i);
                    assert!(q.is_some(), "no question for seed {seed} index {i}");
                    let Some(q) = q else { continue };
                    *slot = q.exhibit;
                    assert!(q.answer < q.count, "answer out of range");
                    let shown = &q.choices[..q.count];
                    for (a, x) in shown.iter().enumerate() {
                        assert!(!shown[..a].contains(x), "duplicate choice");
                    }
                    match q.kind {
                        Kind::Era => {
                            let fiction = cat.exhibits[q.exhibit].is_prospective();
                            assert_eq!(q.answer, usize::from(fiction));
                        }
                        Kind::Year | Kind::Title => {
                            assert_eq!(q.choices[q.answer], q.exhibit, "right answer misplaced");
                        }
                    }
                    if q.kind == Kind::Year {
                        for (a, x) in shown.iter().enumerate() {
                            for y in &shown[..a] {
                                assert_ne!(year_of(cat, *x), year_of(cat, *y), "same year twice");
                            }
                        }
                    }
                }
                for (a, x) in seen.iter().enumerate() {
                    assert!(!seen[..a].contains(x), "exhibit repeated in a game");
                }
            }
        }
    }
}
