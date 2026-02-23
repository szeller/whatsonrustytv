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
  cargo clippy --all-targets

# Format code
fmt:
  cargo fmt

# Run test coverage report
coverage:
  cargo tarpaulin --out html --output-dir coverage

# Full CI check (lint + test)
ci: lint test

# Format, lint, and test
prep: fmt lint test

# Install git pre-commit hook
hook-install:
  bash scripts/install-hooks.sh
