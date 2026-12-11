//! Valuation modules written in WebAssembly text.

mod stuck;

pub use stuck::{blocking, spin};

const WRITE: &str = r#"(import "wasi_snapshot_preview1" "fd_write"
    (func $write (param i32 i32 i32 i32) (result i32)))"#;

/// A module that runs `prelude` and then prints `text` to stdout.
fn module(prelude: &str, text: &str) -> Vec<u8> {
    let data = text.replace('\\', "\\\\").replace('"', "\\\"");
    let length = text.len();
    wat::parse_str(format!(
        r#"(module {WRITE} (memory (export "memory") 1) (data (i32.const 64) "{data}")
          (func (export "_start") {prelude}
            (i32.store (i32.const 0) (i32.const 64)) (i32.store (i32.const 4) (i32.const {length}))
            (drop (call $write (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 8)))))"#
    ))
    .unwrap()
}

pub fn prints(text: &str) -> Vec<u8> {
    module("", text)
}

/// Grows its memory to `megabytes` MiB, trapping if it cannot, then prints `text`.
pub fn grows(megabytes: u32, text: &str) -> Vec<u8> {
    let pages = megabytes * 16;
    let grow = format!(
        "(loop $l (if (i32.eq (memory.grow (i32.const 16)) (i32.const -1)) (then unreachable))
           (br_if $l (i32.lt_u (memory.size) (i32.const {pages}))))"
    );
    module(&grow, text)
}

/// A finite valuation.
pub fn value(loss: &str, recovery_seconds: &str) -> Vec<u8> {
    prints(&json(loss, recovery_seconds))
}

pub fn json(loss: &str, recovery_seconds: &str) -> String {
    format!(r#"{{"permanent_loss":"{loss}","recovery_seconds":{recovery_seconds}}}"#)
}

pub fn infinite() -> Vec<u8> {
    prints(r#"{"permanent_loss":"INFINITE"}"#)
}

/// Not a WebAssembly module at all.
pub fn broken() -> Vec<u8> {
    b"not a module".to_vec()
}
