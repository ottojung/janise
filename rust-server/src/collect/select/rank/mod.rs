mod selection;
use super::{Effective, Loss, Valuation};
pub(super) use selection::Rated;
pub use selection::Selection;

#[derive(Clone, Copy)]
pub struct Rank {
    pub loss: Loss,
    pub recovery: Option<f64>,
}

impl Rank {
    pub fn negligible(self) -> bool {
        self.loss == Loss::None && self.recovery == Some(0.0)
    }
    pub fn tier(self) -> (Loss, bool) {
        (self.loss, self.recovery.is_none())
    }
    pub fn cost(self) -> f64 {
        1.0 + self.recovery.unwrap_or(0.0)
    }
}

pub fn rank(effective: &Effective) -> Option<Rank> {
    match effective.valuation() {
        Valuation::Infinite { .. } => None,
        Valuation::Finite(value) => Some(Rank {
            loss: value.permanent_loss,
            recovery: value.recovery_seconds,
        }),
    }
}
