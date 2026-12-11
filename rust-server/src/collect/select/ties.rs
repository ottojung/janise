use super::{Candidate, World};

/// Break a valuation tie by older access time, then larger size, then path.
/// Sizes are measured only when access times leave a tie.
pub fn break_tie(world: &dyn World, candidates: &[Candidate], tied: Vec<usize>) -> Option<usize> {
    let times: Vec<(i128, usize)> = tied
        .iter()
        .map(|&i| (world.atime(&candidates[i].path), i))
        .collect();
    let oldest = times.iter().map(|t| t.0).min()?;
    let tied: Vec<usize> = times
        .into_iter()
        .filter(|t| t.0 == oldest)
        .map(|t| t.1)
        .collect();
    if tied.len() == 1 {
        return Some(tied[0]);
    }
    let sizes: Vec<(u64, usize)> = tied
        .iter()
        .map(|&i| (world.size(&candidates[i].path), i))
        .collect();
    let largest = sizes.iter().map(|s| s.0).max()?;
    let tied = sizes.into_iter().filter(|s| s.0 == largest).map(|s| s.1);
    tied.min_by(|&a, &b| candidates[a].path.cmp(&candidates[b].path))
}
