# Janise

Janise is a native Rust daemon for reclaiming space across filesystems
reachable beneath one configured namespace root.
It periodically measures available space, consults registered path valuations
(fuel-metered WebAssembly modules), warns of likely moves, stages items in a recoverable bin, and deletes
selected filesystem items under pressure. An optional agent can advise the
light-pressure collector and negotiate oversized items with their owners;
emergency collection does not invoke that agent. Nested path registrations
inherit from the most specific registered ancestor. Unregistered items, and
items whose registration's valuation failed, have UNKNOWN permanent loss, which
ranks above NONE and below every known loss; infinite valuations exclude
deletion.

**Status:** alpha. The daemon, the registration CLI, read-only, root-confined
WebAssembly valuations with fuel, memory and output limits, warning and notification hooks,
the optional agent with space negotiation, reversible staging and emergency purging through automatic per-mount bins, the SQLite
registry and retention of deleted paths' registrations are
implemented and covered by acceptance tests on temporary directories. Janise
has not yet been run against a live filesystem. It deletes real data: register
everything you need to keep before pointing it at a root you care about.

See [operating Janise](docs/operating.md) to install it, write valuations,
register paths and run it as a service.
AI agents working on a machine where Janise runs should read
[Janise for AI agents](docs/agents.md).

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
