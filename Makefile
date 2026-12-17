all: lint test build

check: lint test build

lint:
	cargo clippy --workspace -- -D warnings
	cargo check

build:
	cargo build

run:
	cargo run

test:
	cargo test
