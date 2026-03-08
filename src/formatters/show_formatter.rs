use crate::formatters::style::StyleService;
use crate::models::show::Show;
use crate::utils::episode::format_episode_info;
use crate::utils::formatting::{ConsolidatedShow, consolidate_shows};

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

  let padded_time = format!("{time_value:<8}");
  let padded_name = format!("{:<20}", &show.name);

  let episode = match custom_episode {
    Some(ep) => ep.to_string(),
    None => format_episode_info(show.season, show.number),
  };
  let padded_episode = format!("{episode:<10}");

  let styled_time = style.bold(&padded_time);
  let styled_name = style.green(&padded_name);
  let styled_episode = style.yellow(&padded_episode);
  let styled_network = style.bold_cyan(&show.network);
  let styled_type = style.magenta(&show.show_type);

  format!("{styled_time} {styled_name} {styled_episode} ({styled_network}, {styled_type})")
}

/// Format a network header: "`NetworkName`:" + "----------".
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

  for consolidated in consolidate_shows(shows) {
    match consolidated {
      ConsolidatedShow::Single(show) => {
        let has_airtime = show.airtime.as_deref().is_some_and(|a| !a.is_empty());
        output.push(format_show_line(style, &show, has_airtime, None));
      }
      ConsolidatedShow::EpisodeRange { show, range } => {
        output.push(format_show_line(style, &show, true, Some(&range)));
      }
      ConsolidatedShow::MultiEpisode(eps) => {
        for ep in &eps {
          let has_airtime = ep.airtime.as_deref().is_some_and(|a| !a.is_empty());
          output.push(format_show_line(style, ep, has_airtime, None));
        }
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
      airtime: airtime.map(ToString::to_string),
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

  #[test]
  fn test_format_network_empty_shows() {
    let style = PlainStyle;
    let output = format_network(&style, "HBO", &[]);
    // Header only: network name + separator
    assert_eq!(output.len(), 2);
    assert!(output[0].contains("HBO:"));
  }

  #[test]
  fn test_format_network_multi_episode_with_airtime() {
    let style = PlainStyle;
    let shows = vec![
      make_show(1, "Show", Some("21:00"), 1, 1),
      make_show(1, "Show", Some("22:00"), 1, 2),
    ];
    let output = format_network(&style, "HBO", &shows);
    // Header (2 lines) + 2 separate episode lines
    assert_eq!(output.len(), 4);
    assert!(output[2].contains("21:00"));
    assert!(output[3].contains("22:00"));
  }
}
