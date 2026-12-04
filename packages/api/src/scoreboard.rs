//! Shared quiz statistics: fixed-size, so memory stays constant whatever the traffic.

use crate::quiz::QUESTIONS_PER_GAME;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scoreboard {
    pub plays: u32,
    pub best: u8,
    /// `histogram[s]` = number of games finished with score `s`.
    pub histogram: [u32; QUESTIONS_PER_GAME + 1],
}

impl Scoreboard {
    /// Records a finished game. Returns `false` if the score is impossible.
    pub fn record(&mut self, score: usize) -> bool {
        let Some(slot) = self.histogram.get_mut(score) else {
            return false;
        };
        *slot = slot.saturating_add(1);
        self.plays = self.plays.saturating_add(1);
        self.best = self.best.max(u8::try_from(score).unwrap_or(u8::MAX));
        true
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"plays":{},"best":{},"histogram":{:?}}}"#,
            self.plays, self.best, self.histogram
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_valid_scores_and_rejects_invalid_ones() {
        let mut board = Scoreboard::default();
        assert!(board.record(3));
        assert!(board.record(5));
        assert!(!board.record(QUESTIONS_PER_GAME + 1));
        assert_eq!(board.plays, 2);
        assert_eq!(board.best, 5);
        assert_eq!(board.histogram[3], 1);
        assert!(board.to_json().contains(r#""plays":2"#));
    }
}
