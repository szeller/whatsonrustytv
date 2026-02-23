use crate::formatters::show_formatter::format_network;
use crate::formatters::style::StyleService;
use crate::models::show::NetworkGroups;

/// Render the full CLI output (header + content + footer).
pub fn render_output(
    style: &dyn StyleService,
    network_groups: &NetworkGroups,
    date: &str,
) -> Vec<String> {
    let mut lines = Vec::new();
    let version = env!("CARGO_PKG_VERSION");
    let separator = "=".repeat(30);

    // Header
    lines.push(String::new());
    lines.push(format!("WhatsOnTV v{version}"));
    lines.push(separator.clone());
    lines.push(format!("Shows for {date}"));
    lines.push(String::new());

    // Content
    if network_groups.is_empty() {
        lines.push("No shows found for the specified criteria.".to_string());
    } else {
        let networks: Vec<&String> = network_groups.keys().collect();
        for (i, network) in networks.iter().enumerate() {
            if i > 0 {
                lines.push(String::new()); // Blank line between networks
            }
            let shows = &network_groups[*network];
            let formatted = format_network(style, network, shows);
            lines.extend(formatted);
        }
    }

    // Footer
    lines.push(String::new());
    lines.push(separator);
    lines.push("Data provided by TVMaze API (https://api.tvmaze.com)".to_string());

    lines
}
