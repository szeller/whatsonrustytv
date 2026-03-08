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

## Architecture

### Module Structure

- `src/api/` — HTTP client trait (`HttpClient`), TVMaze API types, response transformation
- `src/cli.rs` — CLI argument parsing via clap derive API
- `src/config.rs` — `AppConfig` loaded from `config.json`, merged with CLI args into `ShowOptions`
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
```

### Key Patterns

- **Trait-based DI**: `HttpClient` and `StyleService` traits enable testing without mocks
- **Parallel fetching**: `tokio::join!` fetches broadcast and streaming schedules concurrently
- **BTreeMap for groups**: `NetworkGroups = BTreeMap<String, Vec<Show>>` keeps networks sorted
- **Pedantic clippy**: `[lints.clippy]` in Cargo.toml enables pedantic warnings

## Configuration

`config.json` uses camelCase field names (serde `rename_all = "camelCase"`):

```json
{
  "country": "US",
  "timezone": "America/New_York",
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

Environment variable overrides:
- `CONFIG_FILE` — Path to config file (default: `config.json`)
- `SLACK_TOKEN` — Overrides `slack.token`
- `SLACK_CHANNEL` — Overrides `slack.channelId`
- `NO_COLOR` — Disables colored output
- `LOG_FORMAT` — Set to `json` for structured JSON log output (for Lambda/CloudWatch)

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
