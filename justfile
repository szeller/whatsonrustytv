# Build the project
build:
  cargo build

# Run the CLI
run *ARGS:
  cargo run -- {{ARGS}}

# Run all tests
test:
  cargo test

# Run clippy linter
lint:
  cargo clippy -- -D warnings

# Format code
fmt:
  cargo fmt

# Full CI check (lint + test)
ci: lint test

# Format, lint, and test
prep: fmt lint test
