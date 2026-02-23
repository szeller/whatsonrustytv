use std::collections::HashSet;

use crate::formatters::style::StyleService;
use crate::models::show::Show;
use crate::utils::episode::{format_episode_info, format_episode_ranges};
use crate::utils::network::{all_no_airtime, group_by_show_id, sort_shows_by_time};

const NO_AIRTIME: &str = "N/A";

/// Format a single show line with padding and styling.
fn format_show_line(
    style: &dyn StyleService,
    show: &Show,
    use_airtime: bool,
    custom_episode: Option<&str>,
) -> String {
    let time_value = if use_airtime {
        show.airtime.as_deref().unwrap_or(NO_AIRTIME)
    } else {
        NO_AIRTIME
    };

    let padded_time = format!("{:<8}", time_value);
    let padded_name = format!("{:<20}", &show.name);

    let episode = match custom_episode {
        Some(ep) => ep.to_string(),
        None => format_episode_info(show.season, show.number),
    };
    let padded_episode = format!("{:<10}", episode);

    let styled_time = style.bold(&padded_time);
    let styled_name = style.green(&padded_name);
    let styled_episode = style.yellow(&padded_episode);
    let styled_network = style.bold_cyan(&show.network);
    let styled_type = style.magenta(&show.show_type);

    format!(
        "{} {} {} ({}, {})",
        styled_time, styled_name, styled_episode, styled_network, styled_type
    )
}

/// Format a network header: "NetworkName:" + "----------".
fn format_network_header(style: &dyn StyleService, network: &str) -> Vec<String> {
    let header = format!("{network}:");
    let separator = "-".repeat(header.len());
    vec![style.bold_cyan(&header), style.dim(&separator)]
}

/// Format all shows within a single network.
pub fn format_network(style: &dyn StyleService, network: &str, shows: &[Show]) -> Vec<String> {
    if shows.is_empty() {
        return format_network_header(style, network);
    }

    let mut output = format_network_header(style, network);

    // Sort shows by time
    let mut sorted = shows.to_vec();
    sort_shows_by_time(&mut sorted);

    // Group by show ID
    let show_groups = group_by_show_id(&sorted);

    // Track which show IDs we've already processed
    let mut processed_ids = HashSet::new();

    for show in &sorted {
        let show_id = show.id.to_string();
        if processed_ids.contains(&show_id) {
            continue;
        }
        processed_ids.insert(show_id.clone());

        let group = match show_groups.get(&show_id) {
            Some(g) => g,
            None => continue,
        };

        if group.len() == 1 {
            // Single episode
            let has_airtime = show.airtime.as_deref().is_some_and(|a| !a.is_empty());
            output.push(format_show_line(style, show, has_airtime, None));
        } else if all_no_airtime(group) {
            // Multiple episodes, all without airtime -> episode range
            let mut eps = group.clone();
            eps.sort_by(|a, b| a.season.cmp(&b.season).then(a.number.cmp(&b.number)));
            let range = format_episode_ranges(&eps);
            let first = &eps[0];
            output.push(format_show_line(style, first, true, Some(&range)));
        } else {
            // Multiple episodes with different airtimes -> separate lines
            let mut eps = group.clone();
            sort_shows_by_time(&mut eps);
            for ep in &eps {
                let has_airtime = ep.airtime.as_deref().is_some_and(|a| !a.is_empty());
                output.push(format_show_line(style, ep, has_airtime, None));
            }
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formatters::style::PlainStyle;

    fn make_show(id: i64, name: &str, airtime: Option<&str>, season: i32, number: i32) -> Show {
        Show {
            id,
            name: name.to_string(),
            show_type: "Scripted".to_string(),
            language: Some("English".to_string()),
            genres: vec![],
            network: "HBO (US)".to_string(),
            summary: None,
            airtime: airtime.map(|s| s.to_string()),
            season,
            number,
        }
    }

    #[test]
    fn test_format_show_line_with_airtime() {
        let style = PlainStyle;
        let show = make_show(1, "Industry", Some("21:00"), 4, 7);
        let line = format_show_line(&style, &show, true, None);
        assert!(line.contains("21:00"));
        assert!(line.contains("Industry"));
        assert!(line.contains("S04E07"));
        assert!(line.contains("HBO (US)"));
        assert!(line.contains("Scripted"));
    }

    #[test]
    fn test_format_show_line_no_airtime() {
        let style = PlainStyle;
        let show = make_show(1, "Stream Show", None, 1, 1);
        let line = format_show_line(&style, &show, false, None);
        assert!(line.contains("N/A"));
    }

    #[test]
    fn test_format_network_with_episode_range() {
        let style = PlainStyle;
        let shows = vec![
            make_show(1, "Binge Show", None, 1, 1),
            make_show(1, "Binge Show", None, 1, 2),
            make_show(1, "Binge Show", None, 1, 3),
        ];
        let output = format_network(&style, "Netflix", &shows);
        // Should have header (2 lines) + 1 combined line
        assert_eq!(output.len(), 3);
        assert!(output[2].contains("S01E01-03"));
    }
}
