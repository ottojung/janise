use super::{Env, Fake, events, query};

#[test]
fn whereis_reports_staging_ancestor_purge_and_multiple_generations() {
    let env = Env::new();
    env.file("tree/file", 10000);
    let config = env.config(80000, 55000);
    env.wake(&Fake::new(&env, 75000), &config);
    let rows = events(&env);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].original, env.at("tree"));
    assert!(query(&env, "tree/file").contains(rows[0].payload.join("file").to_str().unwrap()));
    env.wake(&Fake::new(&env, 0), &config);
    assert!(events(&env)[0].purged);
    assert!(query(&env, "tree/file").contains("permanently purged at"));
    env.file("tree/file", 10000);
    env.wake(&Fake::new(&env, 75000), &config);
    assert_eq!(events(&env).len(), 2);
    let report = query(&env, "tree/file");
    assert!(report.contains("in bin at") && report.contains("permanently purged at"));
}

#[test]
fn whereis_resolves_a_binned_file_without_a_trailing_separator() {
    let env = Env::new();
    env.file("file", 100);
    env.wake(&Fake::new(&env, 75000), &env.config(80000, 55000));
    let report = query(&env, "file");
    assert!(report.contains("in bin at"), "{report}");
}
