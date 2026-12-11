use super::{Env, JANISE, wasm};
use janise::collect::{System, World};
use janise::config::Config;
use janise::valuation::Raw;
use std::time::{Duration, Instant};

#[test]
fn memory_output_and_wall_clock_limits_bound_a_valuation() {
    let env = Env::new();
    let fifo = std::ffi::CString::new(env.at("pipe").to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let config = Config {
        valuation_memory_limit: 64_000_000,
        output_limit: 100,
        invocation_timeout: Duration::from_millis(300),
        ..env.config(3, 2, 1)
    };
    let run = |module: Vec<u8>| {
        let file = env.temp.path().join("module.wasm");
        std::fs::write(&file, module).unwrap();
        let world = System {
            janise: JANISE.into(),
        };
        world.valuate(&file, &env.root, &config)
    };
    let start = Instant::now();
    for module in [
        wasm::blocking("pipe"),
        wasm::grows(128, "x"),
        wasm::prints(&"x".repeat(101)),
    ] {
        assert!(matches!(run(module), Raw::Failed(_)));
    }
    assert!(start.elapsed() < Duration::from_secs(3));
    for module in [wasm::grows(16, "x"), wasm::prints(&"x".repeat(100))] {
        assert!(matches!(run(module), Raw::Output(_)));
    }
}
