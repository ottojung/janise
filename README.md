# Janise

Janise is a native Rust daemon for reclaiming space across filesystems
reachable beneath one configured namespace root.
It periodically measures available space and evaluates registered paths with
fuel-metered WebAssembly modules. Under light pressure it stages items in a
recoverable bin. In an emergency it permanently purges binned items first.
An optional agent advises light-pressure staging. Nested path registrations
inherit from the most specific registered ancestor. Unregistered items, and
items whose registration's valuation failed, have UNKNOWN permanent loss, which
ranks above NONE and below every known loss; infinite valuations exclude
deletion.

**Status:** alpha. The daemon, the registration CLI, read-only, root-confined
WebAssembly valuations with fuel, memory and output limits, notification hooks,
the optional agent, automatic per-mount bins, the SQLite registry and retention
of deleted paths' registrations are covered by acceptance tests on temporary
directories. Janise can permanently remove data. Register everything you need
to keep before pointing it at a root you care about.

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
