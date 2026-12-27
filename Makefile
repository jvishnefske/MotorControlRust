.PHONY: build test coverage clean doc check fmt

# Default target
all: build

# Build for embedded target
build:
	cargo build --release

# Build for host target (for testing)
build-host:
	cargo build --target x86_64-unknown-linux-gnu

# Run tests (on host, not embedded target)
test:
	cargo test --target x86_64-unknown-linux-gnu

# Line coverage of the host tests as lcov.info (cargo-llvm-cov), read by SonarCloud
coverage:
	cargo llvm-cov --target x86_64-unknown-linux-gnu --lcov --output-path lcov.info

# Clean build artifacts
clean:
	cargo clean
	rm -f lcov.info

# Generate documentation
doc:
	cargo doc --no-deps

# Check compilation without building
check:
	cargo check --release

# Format code
fmt:
	cargo fmt

# Format check (for CI)
fmt-check:
	cargo fmt -- --check

# Clippy lints
clippy:
	cargo clippy --release -- -D warnings

# Flash to hardware (requires probe-rs)
flash:
	cargo run --release
