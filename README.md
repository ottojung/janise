# Coexecutive

Coexecutive is an independent Rust project for remote execution with disposable
computational results. The intended service accepts a Dockerfile and execution
script, assigns a random job ID, reuses cached container build layers, and
exposes completed results as read-only downloads. Under disk pressure it evicts
least-recently accessed result sets, while retaining small inputs and hashes of
larger inputs for configurable periods to support conditional replay.

A hash verifies a recovered input but cannot reconstruct it. Exact replay is not
guaranteed.

**Status:** repository scaffold only. Remote execution, artifact serving,
retention, garbage collection and replay are not implemented yet.

## Development

Use the pinned Rust toolchain (1.93.0), rustfmt, Clippy, Git and Make.

```sh
make test
make build
target/release/coexecutive --version
```

The structural source linter is inherited from
[Skrynia](https://github.com/ottojung/Skrynia), originally from Ivanka.
See [AGENTS.md](AGENTS.md) for development rules and
[intent records](docs/intent-records/) for current requirements.

## Container and CI

```sh
make docker-build
docker run --rm coexecutive:local --version
```

GitHub Actions tests the Rust project, builds a non-root container, and verifies
the image before any explicit manual registry publication. A scaffold image is
not a functioning execution service. Deployment is separate from publication.

Coexecutive is Free Software under AGPL-3.0-or-later.
