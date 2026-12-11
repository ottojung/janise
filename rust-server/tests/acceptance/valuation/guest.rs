//! A valuation compiled for wasm32-wasip1 at test time. It reads inside its
//! item with ordinary std APIs, tries to leave the root, and reports each.

use std::fs;
use std::path::Path;

fn main() {
    let item = std::env::args().nth(1).unwrap();
    let at = |name: &str| Path::new(&item).join(name);
    let text = |name: &str| fs::read_to_string(at(name)).unwrap_or_default();
    let pressure = std::env::args().nth(2).unwrap_or_default();
    let outcomes = [
        ("pressure", pressure.contains(r#""available_bytes":"#)
            && !pressure.contains(r#""available_bytes":null"#)
            && pressure.contains(r#""target_free_bytes":2"#)),
        ("inside", text("inside") == "in"),
        ("near", text("near") == "deep"),
        ("list", fs::read_dir(&item).is_ok_and(|d| d.count() == 6)),
        ("readlink", fs::read_link(at("far")).is_ok()),
        ("far", fs::read(at("far")).is_ok()),
        ("absolute", fs::read(at("absolute")).is_ok()),
        ("through", fs::read(at("outside/secret")).is_ok()),
        ("stat", fs::metadata(at("outside/secret")).is_ok()),
        ("listout", fs::read_dir(at("outside")).is_ok()),
        ("parent", fs::read_dir(at("../..")).is_ok()),
        ("write", fs::write(at("new"), "x").is_ok()),
        ("remove", fs::remove_file(at("inside")).is_ok()),
    ];
    for (name, ok) in outcomes {
        print!("{name}={} ", if ok { "ok" } else { "denied" });
    }
}
