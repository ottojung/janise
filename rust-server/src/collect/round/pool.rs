use super::Mount;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The mounts of one filesystem pool: one shared space budget. `rep` is
/// the representative point whose available space is measured.
pub struct Pool {
    pub id: u64,
    pub rep: PathBuf,
    pub targets: HashSet<PathBuf>,
    pub points: Vec<PathBuf>,
}

/// Group mounts by pool, in representative-point order.
pub fn groups(mounts: &[Mount]) -> Vec<Pool> {
    let mut by_pool: HashMap<u64, Vec<&Mount>> = HashMap::new();
    for mount in mounts {
        by_pool.entry(mount.pool).or_default().push(mount);
    }
    let mut pools: Vec<Pool> = by_pool
        .into_iter()
        .map(|(id, points)| {
            let mut points = points;
            points.sort_by(|a, b| a.point.cmp(&b.point));
            Pool {
                id,
                rep: points[0].point.clone(),
                points: points.iter().map(|m| m.point.clone()).collect(),
                targets: points
                    .iter()
                    .filter(|m| !m.read_only)
                    .map(|m| m.point.clone())
                    .collect(),
            }
        })
        .collect();
    pools.sort_by(|a, b| a.rep.cmp(&b.rep));
    pools
}
