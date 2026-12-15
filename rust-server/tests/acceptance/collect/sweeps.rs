use super::{Env, Fake, wasm};

#[test]
fn recreated_targets_do_not_starve_other_candidates() {
    let env = Env::new();
    env.file("a", 1);
    env.file("b", 100);
    let hook = env.script("recreate", "printf x > \"$1\"");
    env.register(
        "a",
        &wasm::value("NONE", "0"),
        &["--notification-script", hook.to_str().unwrap()],
    );
    env.register("b", &wasm::value("NONE", "1"), &[]);
    let config = env.config(800, 550);
    env.wake(&Fake::new(&env, 0), &config);
    assert!(env.at("a").exists());
    assert!(!env.at("b").exists());
}

#[test]
fn a_recreated_path_with_an_outstanding_copy_is_not_staged_again() {
    let env = Env::new();
    env.file("a", 100);
    let hook = env.script("recreate", "printf x > \"$1\"");
    env.register(
        "a",
        &wasm::value("NONE", "0"),
        &["--notification-script", hook.to_str().unwrap()],
    );
    let config = env.config(800, 550);
    let world = Fake::new(&env, 850);
    env.wake(&world, &config);
    env.wake(&world, &config);
    let db = janise::registry::open_read_only(&env.paths.registry()).unwrap();
    let bins = janise::registry::bins(&db).unwrap();
    assert_eq!(
        bins.iter()
            .map(|b| std::fs::read_dir(&b.path).unwrap().count())
            .sum::<usize>(),
        1
    );
    assert_eq!(std::fs::read(env.at("a")).unwrap(), b"x");
}
