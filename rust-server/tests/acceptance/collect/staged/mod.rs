mod blocked;
mod notice;
mod purge;
mod recovery;
mod sealed;

use super::{Env, Fake, wasm};
use janise::{collect::World, registry};
use std::{fs, path::PathBuf};

fn payload(env: &Env, name: &str) -> PathBuf {
    let db = registry::open_read_only(&env.paths.registry()).unwrap();
    for bin in registry::bins(&db).unwrap() {
        for entry in fs::read_dir(bin.path).unwrap().flatten() {
            let dir = entry.path();
            let file = fs::File::open(dir.join("receipt.json")).unwrap();
            let value: serde_json::Value = serde_json::from_reader(file).unwrap();
            if value["original"].as_str() == env.at(name).to_str() {
                return dir.join("item");
            }
        }
    }
    panic!("no bin entry for {name}")
}

#[test]
fn bin_credit_stops_staging_without_increasing_df_and_restore_survives_a_wake() {
    let env = Env::new();
    for file in ["a", "b", "c", "d"] {
        env.file(file, 100);
    }
    let world = Fake::new(&env, 1000);
    let config = env.config(750, 550);
    env.wake(&world, &config);
    assert_eq!(world.available(&env.root).unwrap(), 600);
    assert!(env.at("c").exists() && env.at("d").exists());
    let a = payload(&env, "a");
    assert_eq!(fs::metadata(&a).unwrap().len(), 100);
    env.wake(&world, &config);
    assert!(a.exists() && env.at("c").exists() && env.at("d").exists());
    fs::rename(&a, env.at("a")).unwrap();
    assert_eq!(fs::metadata(env.at("a")).unwrap().len(), 100);
}
