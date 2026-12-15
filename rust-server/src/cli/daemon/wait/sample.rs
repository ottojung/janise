use super::{World, config};
use std::collections::{HashMap, HashSet};

pub fn low(world: &dyn World, config: &config::Config) -> HashSet<u64> {
    let mut measured = HashMap::new();
    for mount in world
        .mounts(&config.root)
        .into_iter()
        .filter(|m| !m.read_only)
    {
        if !measured.contains_key(&mount.pool)
            && let Ok(bytes) = world.available(&mount.point)
        {
            measured.insert(mount.pool, bytes);
        }
    }
    measured
        .into_iter()
        .filter(|(_, bytes)| *bytes <= config.space_limit_emergency)
        .map(|(pool, _)| pool)
        .collect()
}

pub fn crossed(before: &HashSet<u64>, after: &HashSet<u64>) -> bool {
    after.iter().any(|pool| !before.contains(pool))
}

#[test]
fn only_a_new_emergency_wakes_early() {
    assert!(!crossed(&HashSet::from([1]), &HashSet::from([1])));
    assert!(!crossed(&HashSet::from([1]), &HashSet::new()));
    assert!(crossed(&HashSet::from([1]), &HashSet::from([1, 2])));
    assert!(crossed(&HashSet::new(), &HashSet::from([1])));
}
