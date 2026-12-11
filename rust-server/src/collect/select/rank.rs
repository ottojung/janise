use super::{Effective, Loss, Valuation};

/// Lexicographic deterministic order before access time, size and path.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rank {
    loss: Loss,
    unknown_recovery: bool,
    recovery_bits: u64,
}

impl Rank {
    /// No loss and immediate recovery: the lowest possible rank, decided by path.
    pub fn negligible(&self) -> bool {
        self.loss == Loss::None && !self.unknown_recovery && self.recovery_bits == 0
    }
}

/// Infinitely valued candidates have no rank and are never eligible. A
/// candidate without a valuation ranks as UNKNOWN loss with unknown recovery.
pub fn rank(effective: &Effective) -> Option<Rank> {
    match effective.valuation() {
        Valuation::Infinite { .. } => None,
        Valuation::Finite(finite) => Some(Rank {
            loss: finite.permanent_loss,
            unknown_recovery: finite.recovery_seconds.is_none(),
            recovery_bits: finite.recovery_seconds.map_or(0, f64::to_bits),
        }),
    }
}
