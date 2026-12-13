use super::{Entry, Valuation};

pub fn rank(entry: &Entry) -> (u8, u64) {
    match &entry.receipt.value {
        Valuation::Finite(v) => (
            v.permanent_loss as u8,
            v.recovery_seconds.unwrap_or(f64::INFINITY).to_bits(),
        ),
        Valuation::Infinite { .. } => (u8::MAX, u64::MAX),
    }
}
