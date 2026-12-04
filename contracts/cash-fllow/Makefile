default: build

all: test

test: build
	cargo test

build:
	stellar contract build
	@find ../../target/wasm32v1-none/release -maxdepth 1 -type f -name '*.wasm' -print

fmt:
	cargo fmt --all

clean:
	cargo clean
