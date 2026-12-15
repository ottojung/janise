use super::{Loss, Rated, Selection, best};

pub fn selection(rated: &[Rated], first: usize, useful: u64) -> Selection {
    let estimates = rated
        .iter()
        .filter_map(|r| r.measured.map(|(bytes, _)| (r.index, bytes)))
        .collect();
    // Cached ordering is useful only for known zero permanent loss. Do not
    // reuse a higher-loss ranking that could hide newly cheaper candidates.
    let mut following: Vec<_> = rated
        .iter()
        .filter(|r| {
            r.index != first
                && r.rank.loss == Loss::None
                && r.rank.recovery.is_some()
                && r.measured.is_some_and(|(bytes, _)| bytes >= useful)
        })
        .collect();
    following.sort_by(|a, b| {
        best::score(b)
            .total_cmp(&best::score(a))
            .then_with(|| a.index.cmp(&b.index))
    });
    Selection {
        first,
        following: following.into_iter().map(|r| r.index).collect(),
        estimates,
    }
}
