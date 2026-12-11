# Janise Project Rules

## Non-negotiable Development Methodology

- No unsolicited improvements. Implement only explicitly requested behavior and changes strictly necessary to fulfill it. This includes no unsolicited security fixes, hardening, features, refactors, optimizations, or policy changes. Report unrelated findings or proposed improvements separately; do not implement them without explicit approval. Do not disguise an improvement as a bug fix or prerequisite.
- No backwards compatibility or legacy support. When intent changes, replace the old implementation, interfaces, tests and documentation. Do not retain aliases, adapters, migrations, compatibility flags, fallback protocols, or superseded behavior unless explicitly requested as a new requirement. Git history is the archive.
- Conceptual simplicity is a primary design criterion. The implementation must fit in a maintainer's head. Prefer direct algorithms, small explicit modules, few dependencies and no speculative machinery. Implement the narrowest version that satisfies the current intent; remove unnecessary abstractions rather than accumulating mechanisms.
- Read the current Intent Records and design before starting work. Distinguish explicit requirements from implementation choices. If satisfying a requirement would require changing its meaning, surface the conflict instead of silently changing it.

## Development Rules

- Keep implementation, administration, tests and benchmarks in Rust. Operator-provided hooks may be shell scripts; operator-provided valuations are WebAssembly modules. Documentation describes only the current system.
- Janise is an independent native filesystem janitor. No container runtime or remote execution service is required. Keep Viche-specific policy and unrelated application logic outside this repository.
- Every Rust source (including lint/test code) must have at most 50 nonblank, noncomment code lines. Every directory under Rust source/lint/test trees may have at most 10 direct entries, files and directories combined. Local Rust imports must stay within sibling modules. Apply unmodified default `rustfmt`, and enforce the rules mechanically with the source linter inherited from Skrynia and Ivanka, `cargo fmt --all -- --check`, and strict Clippy checks.
- Test changes against isolated temporary data. Never modify deployed data as part of development or CI. Keep development and deployment separate.
- Keep dependencies minimal. Prefer standard-library facilities.
- Be careful about efficiency without adding speculative optimizations. Avoid filesystem scans, metadata collection, and other expensive work when cheaper information already suffices for a decision. Prefer direct short-circuiting over caching or additional infrastructure.
- Before committing, run the test suite and ensure it passes.

## Testing Requirements

- All tests run with a single command: `make test`
- Tests must complete in under 10 seconds wall-clock time.
- Tests assert stable, general product invariants, including the acceptance criteria in `docs/design.md` and that unnecessary expensive operations are skipped.
- No situational or issue-memorializing tests.
- Aggressively delete obsolete or redundant tests.

## Git Practice

- Commit frequently with small conceptual changes.
- Write helpful commit messages.
- Never squash conceptually unrelated changes.

## Intent Records

Intent Records under `docs/intent-records/*.md` describe the **current desired properties** of Janise. They are not a history of superseded requirements; Git history carries that history. When intent changes, update or remove the live record so it states only current intent.

Every independently referenceable current intent has a stable opaque ID of the form `$id-<16 random decimal digits>`. Generate the digits randomly, give them no mnemonic or sequential meaning, and check existing Intent Records for collisions before use.

Keep the same ID while it denotes the same intent. Group related records into scoped files under `docs/intent-records/`.

If current Intent Records conflict, identify the conflicting IDs and surface the conflict instead of silently choosing one. Distinguish user requirements from proposed implementation choices.
