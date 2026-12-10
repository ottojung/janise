.PHONY: test build lint check source-check

test: source-check lint
	cargo test --locked --lib --bins --tests --examples

lint:
	cargo fmt --all -- --check
	cargo test --locked --test source_lints
	cargo clippy --locked --all-targets -- -D clippy::correctness -D clippy::suspicious -D clippy::perf -D clippy::complexity

build:
	cargo build --locked --release --package janise

check: test

source-check:
	@if git ls-files | grep -E '\.(js|jsx|mjs|cjs|ts|tsx|py|go|c|cpp|java)$$'; then \
	  echo 'Non-Rust implementation source is forbidden'; exit 1; fi
