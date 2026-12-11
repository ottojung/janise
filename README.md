# Janise

Janise is a native Rust daemon for reclaiming space on a unified filesystem.
It periodically measures available space, consults registered path valuations
(instruction-bounded WebAssembly modules), warns of likely deletions, and deletes
selected filesystem items under pressure. An optional agent can advise the
light-pressure collector and negotiate oversized items with their owners;
emergency collection does not invoke that agent. Nested path registrations
inherit from the most specific ancestor whose valuation succeeds. Items without
any successful valuation in their ancestry have the lowest semantic value;
infinite valuations exclude deletion.

**Status:** scaffold only. No daemon, registration CLI, valuation hooks or
filesystem deletion has been implemented. Do not deploy it as a janitor yet.

## Development

Use Rust 1.93.0, Git and Make.

```sh
make test
make build
target/release/janise --version
```

See [AGENTS.md](AGENTS.md) for development rules, [intent records](docs/intent-records/)
for current requirements and [initial design](docs/design.md) for the concrete interfaces and
collection algorithm. All tests must use isolated temporary data.
GitHub Actions runs Rust formatting, structural linting, Clippy and tests.

Janise is Free Software under AGPL-3.0-or-later.
