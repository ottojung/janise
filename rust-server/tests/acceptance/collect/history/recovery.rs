use super::{Env, Fake, events, query};
use janise::registry;
use std::fs;

#[test]
fn history_recovers_receipts_and_expires_only_terminal_events() {
    let env = Env::new();
    env.file("file", 100);
    let config = env.config(800, 550);
    env.wake(&Fake::new(&env, 750), &config);
    let db = registry::open(&env.paths.registry()).unwrap();
    let event = events(&env).pop().unwrap();
    db.execute("DELETE FROM deletion", []).unwrap();
    assert!(query(&env, "file").contains("in bin at"));
    assert!(events(&env).is_empty());
    env.wake(&Fake::new(&env, 2000), &config);
    assert_eq!(events(&env).len(), 1);
    db.execute("UPDATE deletion SET staged_at=0", []).unwrap();
    env.wake(&Fake::new(&env, 2000), &config);
    assert_eq!(events(&env).len(), 1);
    fs::rename(&event.payload, env.at("file")).unwrap();
    env.wake(&Fake::new(&env, 2000), &config);
    let report = query(&env, "file");
    assert!(report.contains("Present at") && report.contains("purge unconfirmed"));
    assert!(!events(&env)[0].purged);
    db.execute("UPDATE deletion SET ended_at=0", []).unwrap();
    env.wake(&Fake::new(&env, 2000), &config);
    assert!(events(&env).is_empty());
}
