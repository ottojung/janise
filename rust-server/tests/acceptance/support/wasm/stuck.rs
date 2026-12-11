//! Modules that never finish on their own.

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
