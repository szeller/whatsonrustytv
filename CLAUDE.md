# CLAUDE.md

This file provides guidance to Claude Code when working with this repository.

## Commands

### Development

```bash
just build        # Build the project (cargo build)
just run          # Run the CLI (cargo run --)
just run -d 2026-02-22  # Run with arguments
just run --slack  # Send to Slack
just run -D --json-log  # Debug with JSON log output
```

### Testing

```bash
just test         # Run all tests (unit + integration)
just coverage     # Run tests with coverage report (cargo-tarpaulin)
```

Unit tests are inline in source files using `#[cfg(test)] mod tests`. Integration tests are in `tests/` directory.

### Linting and Formatting

```bash
just lint         # Run clippy (pedantic lints configured in Cargo.toml)
just fmt          # Format code (2-space indent, 100-char width via rustfmt.toml)
just ci           # Full CI check (lint + test)
just prep         # Format + lint + test
```

### Git Hooks

```bash
just hook-install  # Install pre-commit hook that runs `just ci`
```

### Lambda

```bash
just lambda-build         # Build Lambda binary for ARM64 (requires cargo-lambda)
just lambda-deploy        # Build + deploy via SAM

# Local testing (requires cargo-lambda + SLACK_TOKEN/SLACK_CHANNEL env vars):
just lambda-watch         # Start local Lambda emulator (in one terminal)
just lambda-invoke-local  # Invoke it (in another terminal)

# Smoke test via CLI (same pipeline, no Lambda runtime):
just run --slack          # Uses config.json for Slack credentials

# Test deployed Lambda on AWS:
just lambda-invoke        # Invoke and show response JSON
```

## Architecture

### Module Structure

- `src/api/` — HTTP client trait (`HttpClient`), TVMaze API types, response transformation
- `src/cli.rs` — CLI argument parsing via clap derive API
- `src/bin/lambda.rs` — AWS Lambda handler binary (built with `--features lambda`)
- `src/config.rs` — `AppConfig` loaded from `config.json` or `APP_CONFIG` env var, merged with CLI args into `ShowOptions`
- `src/filters/` — Composable filter pipeline: dedup → valid episodes → type → network → genre → language → airtime → name exclusion
- `src/formatters/` — Text output: `StyleService` trait (colored/plain), show line formatting, header/footer rendering
- `src/slack/` — Slack output: Block Kit types, formatter, API client
- `src/models/` — Domain models: `Show`, `ShowOptions`, `NetworkGroups`
- `src/utils/` — Date/time, episode formatting, network grouping/sorting

### Data Flow

```
CLI args → Config merge → Parallel API fetch (network + web schedules)
  → Transform → Filter pipeline → Group by network
  → Render (console text OR Slack blocks)

Lambda: APP_CONFIG env → Config → Pipeline → Slack blocks → Post to Slack
```

### Key Patterns

- **Trait-based DI**: `HttpClient` and `StyleService` traits enable testing without mocks
- **Parallel fetching**: `tokio::join!` fetches broadcast and streaming schedules concurrently
- **BTreeMap for groups**: `NetworkGroups = BTreeMap<String, Vec<Show>>` keeps networks sorted
- **Pedantic clippy**: `[lints.clippy]` in Cargo.toml enables pedantic warnings

## Configuration

`config.json` is the single source of truth for both local CLI and Lambda deployment. It is **not checked in** (contains secrets). Copy `config.example.json` to `config.json` to get started. Uses camelCase field names (serde `rename_all = "camelCase"`):

```json
{
  "country": "US",
  "timezone": "America/Los_Angeles",
  "types": ["Scripted", "Reality"],
  "networks": ["HBO", "Netflix"],
  "languages": ["English"],
  "minAirtime": "18:00",
  "showNameFilter": ["pattern"],
  "slack": {
    "token": "xoxb-...",
    "channelId": "C...",
    "username": "WhatsOnTV",
    "icon_emoji": ":tv:"
  }
}
```

Environment variable overrides (CLI):
- `CONFIG_FILE` — Path to config file (default: `config.json`)
- `SLACK_TOKEN` — Overrides `slack.token`
- `SLACK_CHANNEL` — Overrides `slack.channelId`
- `NO_COLOR` — Disables colored output

Lambda environment variables (set automatically by `just lambda-deploy` from `config.json`):
- `APP_CONFIG` — JSON-encoded config (filtering options, no slack section)
- `SLACK_TOKEN`, `SLACK_CHANNEL`, `SLACK_USERNAME`, `SLACK_ICON_EMOJI` — From `config.json` slack section
- `DATE` — Optional date override (format: `YYYY-MM-DD`)

### Lambda Deployment

The Lambda binary (`src/bin/lambda.rs`) is built with the `lambda` feature flag. Infrastructure is defined in `template.yaml` (SAM).

`just lambda-deploy` reads `config.json` (both app config and slack credentials), builds the ARM64 binary, and deploys everything to AWS. No manual env vars needed.

## Testing

### Test Helpers

`tests/common/mod.rs` provides:
- `ShowBuilder` — Fluent API for building test `Show` instances
- `ScheduleItemBuilder` — Fluent API for building test `ScheduleItem` instances
- `network_show_details()` / `web_show_details()` — Helpers for `TvMazeShowDetails`
- `default_show_options()` — Default `ShowOptions` for integration tests
- `load_fixture()` — Load JSON fixture files from `tests/fixtures/`

### Fixture Data

`tests/fixtures/` contains sample TVMaze API responses:
- `network_schedule.json` — Network (broadcast) schedule items
- `web_schedule.json` — Web (streaming) schedule items

### Integration Tests

- `tests/filter_pipeline_test.rs` — End-to-end filter pipeline with composed filters
- `tests/text_output_test.rs` — Full text rendering pipeline
- `tests/slack_formatter_test.rs` — Full Slack block formatting and JSON serialization
- `tests/transform_test.rs` — API response transformation with fixtures and builders
- `tests/lambda_handler_test.rs` — Lambda handler end-to-end with `FakeHttpClient` and mock Slack
