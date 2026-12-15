pub(super) fn allowed(name: &str) -> bool {
    matches!(
        name,
        "--module"
            | "--instructions"
            | "--memory"
            | "--root"
            | "--output"
            | "--target-free"
            | "--timeout-ms"
    )
}
