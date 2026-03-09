# What's On TV (Rust)

[![CI Status](https://github.com/szeller/whatsonrustytv/actions/workflows/ci.yml/badge.svg)](https://github.com/szeller/whatsonrustytv/actions)

A Rust CLI tool that fetches TV show schedules from the [TVMaze API](https://www.tvmaze.com/api) and displays them in the terminal or sends them to Slack. Supports filtering by network, type, genre, and language. Can also run as an AWS Lambda for daily automated Slack posts.

## Features

- Fetch TV shows airing on any date from both broadcast networks and streaming services
- Filter by network, show type, genre, and language
- Colorized terminal output grouped by network
- Slack integration with Block Kit formatting
- AWS Lambda deployment for daily automated schedules
- Respects `NO_COLOR` environment variable and `--no-color` flag

## Quick Start

```bash
# Clone and build
git clone https://github.com/szeller/whatsonrustytv.git
cd whatsonrustytv
cargo build --release

# Copy and customize config
cp config.example.json config.json

# Run CLI
cargo run
```

## Commands

```bash
cargo run                              # Show today's TV schedule
cargo run -- -d 2026-02-22             # Show schedule for specific date
cargo run -- -c GB                     # Show schedule for different country
cargo run -- --slack                   # Send schedule to Slack
cargo run -- --slack -d 2026-02-22     # Send specific date to Slack
```

### CLI Options

| Option | Short | Description |
|--------|-------|-------------|
| `--date` | `-d` | Date in YYYY-MM-DD format (default: today) |
| `--country` | `-c` | Country code (default: US) |
| `--types` | `-t` | Show types, comma-separated (e.g., Scripted,Reality) |
| `--networks` | `-n` | Networks, comma-separated (e.g., HBO,Netflix) |
| `--genres` | `-g` | Genres, comma-separated (e.g., Drama,Comedy) |
| `--languages` | `-l` | Languages, comma-separated (e.g., English) |
| `--min-airtime` | | Minimum airtime in HH:MM format (e.g., 18:00) |
| `--slack` | | Send output to Slack instead of console |
| `--no-color` | | Disable colored output |
| `--debug` | `-D` | Enable debug logging |

## Configuration

`config.json` is the single source of truth for both CLI and Lambda. It is not checked in (contains secrets). Copy `config.example.json` to get started:

```json
{
  "country": "US",
  "types": ["Reality", "Scripted"],
  "networks": ["CBS", "Netflix", "HBO"],
  "languages": ["English"],
  "minAirtime": "18:00",
  "showNameFilter": ["Excluded Show"],
  "slack": {
    "token": "xoxb-your-token",
    "channelId": "C01234ABCDE",
    "username": "WhatsOnTV",
    "icon_emoji": ":tv:"
  }
}
```

| Option | Description |
|--------|-------------|
| `country` | Country code for TV listings (US, GB, etc.) |
| `types` | Show types to include (Scripted, Reality, etc.) |
| `networks` | Networks/streaming services to include |
| `languages` | Languages to filter by |
| `minAirtime` | Minimum airtime for broadcast shows (HH:MM) |
| `showNameFilter` | Show names to exclude (regex patterns) |
| `slack.*` | Slack bot configuration (see below) |

## Slack Setup

1. Create a Slack App at [api.slack.com/apps](https://api.slack.com/apps)
2. Add Bot Token Scopes: `chat:write`, `chat:write.public`
3. Install to workspace and copy the Bot User OAuth Token (`xoxb-...`)
4. Get your channel ID from the channel URL (`/archives/C01234ABCDE`)
5. Add credentials to `config.json`

Environment variable overrides:
- `SLACK_TOKEN` overrides `slack.token`
- `SLACK_CHANNEL` overrides `slack.channelId`

## Lambda Deployment

The tool can run as an AWS Lambda function that posts the daily schedule to Slack automatically. Requires [cargo-lambda](https://www.cargo-lambda.info/) and [AWS SAM CLI](https://docs.aws.amazon.com/serverless-application-model/latest/developerguide/install-sam-cli.html).

```bash
just lambda-build    # Build Lambda binary for ARM64
just lambda-deploy   # Build + deploy to AWS (reads config.json)
just lambda-invoke   # Manually invoke deployed Lambda
```

`just lambda-deploy` reads everything from `config.json` — both filtering options and Slack credentials. Infrastructure is defined in `template.yaml` (SAM) and includes a CloudWatch Events rule that triggers daily at midnight UTC.

## Development

Requires [Rust](https://www.rust-lang.org/tools/install) and [just](https://just.systems/).

```bash
just build       # Build the project
just run         # Run the CLI
just test        # Run all tests
just lint        # Run clippy linter
just fmt         # Format code
just ci          # Full CI check (lint + test)
just prep        # Format, lint, and test
just coverage    # Run test coverage report
just hook-install  # Install git pre-commit hook
```

## Project Structure

```
src/
├── api/                # HTTP client, TVMaze API types, transformations
├── bin/
│   └── lambda.rs       # AWS Lambda handler binary
├── cli.rs              # CLI argument parsing (clap)
├── config.rs           # Config loading and merging
├── filters/            # Show filtering pipeline
├── formatters/         # Text output formatting and styling
│   ├── output.rs       # Header/content/footer rendering
│   ├── show_formatter.rs  # Show line and network formatting
│   └── style.rs        # StyleService trait (colored/plain)
├── models/             # Domain models (Show, ShowOptions)
├── slack/              # Slack integration
│   ├── client.rs       # Slack API client
│   ├── formatter.rs    # Block Kit formatter
│   └── types.rs        # Block Kit serde types
├── utils/              # Utility functions (date, episode, network)
├── lib.rs              # Library crate root
└── main.rs             # CLI entry point
tests/
├── common/             # Shared test helpers and builders
├── filter_pipeline_test.rs   # Filter pipeline integration tests
├── lambda_handler_test.rs    # Lambda handler integration tests
├── text_output_test.rs       # Text output integration tests
└── slack_formatter_test.rs   # Slack formatter integration tests
template.yaml               # SAM deployment template
```

## Architecture

- **Async I/O**: Tokio runtime with parallel API fetches via `tokio::join!`
- **Trait-based styling**: `StyleService` trait enables colored/plain output
- **Filter pipeline**: Composable filters (dedup, type, network, genre, language, airtime, name exclusion)
- **Dual output**: Console text or Slack Block Kit, selected by `--slack` flag
- **Lambda support**: Same pipeline runs as AWS Lambda via optional `lambda` feature flag

## License

MIT
