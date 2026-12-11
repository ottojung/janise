use super::{Effective, Loss, Valuation};

/// Lexicographic deterministic order before access time, size and path.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rank {
    valued: bool,
    loss: Loss,
    unknown_recovery: bool,
    recovery_bits: u64,
}

impl Rank {
    pub fn valued(&self) -> bool {
        self.valued
    }

    /// No successful valuation, or no loss and immediate recovery: path decides.
    pub fn negligible(&self) -> bool {
        !self.valued
            || (self.loss == Loss::None && !self.unknown_recovery && self.recovery_bits == 0)
    }
}

/// Infinitely valued candidates have no rank and are never eligible.
pub fn rank(effective: &Effective) -> Option<Rank> {
    match &effective.source {
        None => Some(Rank {
            valued: false,
            loss: Loss::None,
            unknown_recovery: false,
            recovery_bits: 0,
        }),
        Some((_, Valuation::Infinite { .. })) => None,
        Some((_, Valuation::Finite(finite))) => Some(Rank {
            valued: true,
            loss: finite.permanent_loss,
            unknown_recovery: finite.recovery_seconds.is_none(),
            recovery_bits: finite.recovery_seconds.map_or(0, f64::to_bits),
        }),
    }
}
