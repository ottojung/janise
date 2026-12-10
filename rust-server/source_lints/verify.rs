#[test]
fn enforce_project_style() {
    super::check(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
}
