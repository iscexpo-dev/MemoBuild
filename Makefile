.PHONY: all build build-release test test-containerd check fmt lint clean

all: build

build:
	cargo build

build-release:
	cargo build --release

check:
	cargo check
	cargo check --features containerd

test:
	cargo test

test-containerd:
	cargo test --features containerd

fmt:
	cargo fmt

lint:
	cargo clippy --all-targets -- -D warnings

clean:
	cargo clean
