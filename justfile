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

# Check formatting (without modifying)
fmt-check:
  cargo fmt --check

# Full CI check (format check + lint + test)
ci: fmt-check lint test

# Format, lint, and test
prep: fmt lint test

# Install git pre-commit hook
hook-install:
  bash scripts/install-hooks.sh

# Build Lambda binary for ARM64 (requires cargo-lambda)
lambda-build:
  cargo lambda build --release --arm64 --features lambda --bin lambda

# Deploy Lambda via SAM
lambda-deploy: lambda-build
  sam deploy --guided

# Start local Lambda emulator (requires cargo-lambda).
# Set SLACK_TOKEN, SLACK_CHANNEL, and optionally APP_CONFIG env vars first.
lambda-watch:
  cargo lambda watch --features lambda --bin lambda

# Invoke local Lambda emulator (run `just lambda-watch` in another terminal first)
lambda-invoke-local:
  cargo lambda invoke lambda --data-ascii '{}'

# Invoke deployed Lambda on AWS and show the response
lambda-invoke:
  aws lambda invoke --function-name whatsonrustytv-daily-schedule \
    --cli-binary-format raw-in-base64-out \
    --payload '{}' \
    /dev/stdout 2>/dev/null | jq .
