//! Valuation modules written in WebAssembly text.

const WRITE: &str = r#"(import "wasi_snapshot_preview1" "fd_write"
    (func $write (param i32 i32 i32 i32) (result i32)))"#;

/// A module that prints `text` to stdout.
pub fn prints(text: &str) -> Vec<u8> {
    let data = text.replace('\\', "\\\\").replace('"', "\\\"");
    let length = text.len();
    wat::parse_str(format!(
        r#"(module {WRITE} (memory (export "memory") 1) (data (i32.const 64) "{data}")
          (func (export "_start")
            (i32.store (i32.const 0) (i32.const 64)) (i32.store (i32.const 4) (i32.const {length}))
            (drop (call $write (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 8)))))"#
    ))
    .unwrap()
}

/// A finite valuation.
pub fn value(loss: &str, recovery_seconds: &str) -> Vec<u8> {
    let json = format!(r#"{{"permanent_loss":"{loss}","recovery_seconds":{recovery_seconds}}}"#);
    prints(&json)
}

pub fn infinite() -> Vec<u8> {
    prints(r#"{"permanent_loss":"INFINITE"}"#)
}

/// Not a WebAssembly module at all.
pub fn broken() -> Vec<u8> {
    b"not a module".to_vec()
}

/// Loops forever without touching the host.
pub fn spin() -> Vec<u8> {
    let text =
        r#"(module (memory (export "memory") 1) (func (export "_start") (loop $l (br $l))))"#;
    wat::parse_str(text).unwrap()
}

/// Opens `name` under the root for reading and reads it, which blocks on a FIFO.
pub fn blocking(name: &str) -> Vec<u8> {
    let length = name.len();
    wat::parse_str(format!(
        r#"(module (import "wasi_snapshot_preview1" "path_open"
            (func $open (param i32 i32 i32 i32 i32 i64 i64 i32 i32) (result i32)))
          (import "wasi_snapshot_preview1" "fd_read" (func $read (param i32 i32 i32 i32) (result i32)))
          (memory (export "memory") 1) (data (i32.const 64) "{name}")
          (func (export "_start")
            (drop (call $open (i32.const 3) (i32.const 1) (i32.const 64) (i32.const {length})
              (i32.const 0) (i64.const 2) (i64.const 0) (i32.const 0) (i32.const 0)))
            (i32.store (i32.const 8) (i32.const 128)) (i32.store (i32.const 12) (i32.const 16))
            (drop (call $read (i32.load (i32.const 0)) (i32.const 8) (i32.const 1) (i32.const 16)))))"#
    ))
    .unwrap()
}
