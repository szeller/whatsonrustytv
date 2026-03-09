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

# Deploy Lambda via SAM (reads all config from config.json, including slack)
lambda-deploy: lambda-build
  #!/usr/bin/env bash
  set -euo pipefail
  # Read slack and app config from config.json (single source of truth)
  SLACK_TOKEN=$(jq -r '.slack.token' config.json)
  SLACK_CHANNEL=$(jq -r '.slack.channelId' config.json)
  SLACK_USERNAME=$(jq -r '.slack.username // "WhatsOnTV"' config.json)
  SLACK_ICON_EMOJI=$(jq -r '.slack.icon_emoji // ":tv:"' config.json)
  APP_CONFIG=$(jq -c 'del(.slack)' config.json)
  if [ "$SLACK_TOKEN" = "null" ] || [ -z "$SLACK_TOKEN" ]; then
    echo "Error: slack.token not found in config.json" >&2; exit 1
  fi
  if [ "$SLACK_CHANNEL" = "null" ] || [ -z "$SLACK_CHANNEL" ]; then
    echo "Error: slack.channelId not found in config.json" >&2; exit 1
  fi
  # Build CloudFormation params file (avoids SAM JSON quoting issues)
  jq -n \
    --arg token "$SLACK_TOKEN" \
    --arg channel "$SLACK_CHANNEL" \
    --arg username "$SLACK_USERNAME" \
    --arg emoji "$SLACK_ICON_EMOJI" \
    --arg config "$APP_CONFIG" \
    '[
      {ParameterKey: "SlackToken", ParameterValue: $token},
      {ParameterKey: "SlackChannel", ParameterValue: $channel},
      {ParameterKey: "SlackUsername", ParameterValue: $username},
      {ParameterKey: "SlackIconEmoji", ParameterValue: $emoji},
      {ParameterKey: "AppConfig", ParameterValue: $config}
    ]' > /tmp/whatsonrustytv-params.json
  # Package and upload the Lambda artifact
  sam package \
    --region us-east-2 \
    --resolve-s3 \
    --output-template-file /tmp/whatsonrustytv-packaged.yaml
  # Deploy via CloudFormation (handles JSON params correctly via file://)
  aws cloudformation deploy \
    --stack-name whatsonrustytv \
    --region us-east-2 \
    --template-file /tmp/whatsonrustytv-packaged.yaml \
    --capabilities CAPABILITY_IAM \
    --parameter-overrides file:///tmp/whatsonrustytv-params.json \
    --tags project=whatsonrustytv \
    --no-fail-on-empty-changeset
  rm -f /tmp/whatsonrustytv-params.json /tmp/whatsonrustytv-packaged.yaml
  echo "Deploy complete. All config read from config.json."

# Start local Lambda emulator (requires cargo-lambda).
# Set SLACK_TOKEN and SLACK_CHANNEL env vars (or use config.json slack section via CLI instead).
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
