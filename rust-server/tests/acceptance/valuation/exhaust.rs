use super::{Env, Fake, JANISE, Temp, wasm};
use janise::collect::{System, World};
use janise::hooks::WARNING_FILE;
use janise::registry;
use janise::valuation::Raw;
use std::time::{Duration, Instant};

#[test]
fn exhaustion_deletes_only_that_registrations_stored_module() {
    let env = Env::new();
    env.file("e/f/data", 10);
    env.file("e/f/g/data", 10);
    let original = env.register("e/f", &wasm::spin(), &[]);
    env.register("e", &wasm::value("MAJOR", "0"), &[]);
    env.register("e/f/g", &wasm::value("NONE", "0"), &[]);
    let mut config = env.config(3000, 2000, 1000);
    config.valuation_instruction_limit = 10_000;
    env.wake(&Fake::new(&env, 2500), &config);
    let items = registry::read(&env.paths.registry()).unwrap();
    let module = |path| items.iter().find(|i| i.path == env.at(path));
    assert!(!module("e/f").unwrap().valuation_module().exists());
    assert!(module("e").unwrap().valuation_module().exists());
    assert!(original.exists() && env.at("e/f/data").exists());
    let warning = std::fs::read_to_string(env.at("e/f").join(WARNING_FILE)).unwrap();
    assert!(warning.contains("10000 executed WebAssembly instructions"));
}

#[test]
fn the_wall_clock_backstop_deletes_nothing() {
    let temp = Temp::new();
    let fifo = temp.path().join("pipe");
    let name = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let module = temp.path().join("module.wasm");
    std::fs::write(&module, wasm::blocking("pipe")).unwrap();
    let backstop = Duration::from_millis(300);
    let world = System {
        janise: JANISE.into(),
        backstop,
    };
    let start = Instant::now();
    let raw = world.valuate(&module, &fifo, temp.path(), 1_000_000);
    assert!(matches!(raw, Raw::Failed(_)));
    assert!(start.elapsed() < Duration::from_secs(3));
    assert!(module.exists() && fifo.exists());
}
