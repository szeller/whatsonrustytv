use clap::Parser;

/// TV schedule viewer — shows what's on TV today.
#[derive(Parser, Debug)]
#[command(name = "whatsontv", version, about)]
pub struct CliArgs {
  /// Date in YYYY-MM-DD format (default: today)
  #[arg(short = 'd', long)]
  pub date: Option<String>,

  /// Country code (e.g., US, GB, CA)
  #[arg(short = 'c', long, default_value = "US")]
  pub country: String,

  /// Show types to include (comma-separated, e.g., Scripted,Reality)
  #[arg(short = 't', long, value_delimiter = ',')]
  pub types: Vec<String>,

  /// Networks to include (comma-separated, e.g., HBO,Netflix)
  #[arg(short = 'n', long, value_delimiter = ',')]
  pub networks: Vec<String>,

  /// Genres to include (comma-separated, e.g., Drama,Comedy)
  #[arg(short = 'g', long, value_delimiter = ',')]
  pub genres: Vec<String>,

  /// Languages to include (comma-separated, e.g., English,Spanish)
  #[arg(short = 'l', long, value_delimiter = ',')]
  pub languages: Vec<String>,

  /// Minimum airtime in HH:MM 24-hour format (e.g., 18:00)
  #[arg(long)]
  pub min_airtime: Option<String>,

  /// Enable debug logging
  #[arg(short = 'D', long)]
  pub debug: bool,

  /// Disable colored output
  #[arg(long)]
  pub no_color: bool,

  /// Send output to Slack instead of console
  #[arg(long)]
  pub slack: bool,
}
