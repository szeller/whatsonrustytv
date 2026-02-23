use std::collections::BTreeMap;

use crate::models::show::Show;

/// Format a single episode range string.
fn format_range(season: i32, start: i32, end: i32) -> String {
    if start == end {
        format!("S{:02}E{:02}", season, start)
    } else {
        format!("S{:02}E{:02}-{:02}", season, start, end)
    }
}

/// Format episodes into a compact representation with ranges.
/// e.g., "S01E01-03, S01E05, S02E01-02"
pub fn format_episode_ranges(episodes: &[Show]) -> String {
    if episodes.is_empty() {
        return String::new();
    }

    // Group episode numbers by season
    let mut season_groups: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for ep in episodes {
        let season = if ep.season > 0 { ep.season } else { 1 };
        let number = if ep.number > 0 { ep.number } else { 1 };
        season_groups.entry(season).or_default().push(number);
    }

    let mut formatted_seasons = Vec::new();

    for (season, mut episode_numbers) in season_groups {
        episode_numbers.sort();
        if episode_numbers.is_empty() {
            continue;
        }

        let mut ranges = Vec::new();
        let mut range_start = episode_numbers[0];
        let mut range_end = range_start;

        for &num in &episode_numbers[1..] {
            if num == range_end + 1 {
                range_end = num;
            } else {
                ranges.push(format_range(season, range_start, range_end));
                range_start = num;
                range_end = num;
            }
        }
        ranges.push(format_range(season, range_start, range_end));

        formatted_seasons.push(ranges.join(", "));
    }

    formatted_seasons.join(", ")
}

/// Format a single episode as "S01E07".
pub fn format_episode_info(season: i32, number: i32) -> String {
    let has_season = season > 0;
    let has_episode = number > 0;

    if !has_season && !has_episode {
        return String::new();
    }

    let mut result = String::new();
    if has_season {
        result.push_str(&format!("S{:02}", season));
    }
    if has_episode {
        result.push_str(&format!("E{:02}", number));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_ep(season: i32, number: i32) -> Show {
        Show {
            id: 1,
            name: "Test".to_string(),
            show_type: "Scripted".to_string(),
            language: None,
            genres: vec![],
            network: "HBO".to_string(),
            summary: None,
            airtime: None,
            season,
            number,
        }
    }

    #[test]
    fn test_format_episode_info() {
        assert_eq!(format_episode_info(1, 7), "S01E07");
        assert_eq!(format_episode_info(12, 3), "S12E03");
        assert_eq!(format_episode_info(0, 0), "");
    }

    #[test]
    fn test_format_episode_ranges_single() {
        let eps = vec![make_ep(1, 5)];
        assert_eq!(format_episode_ranges(&eps), "S01E05");
    }

    #[test]
    fn test_format_episode_ranges_consecutive() {
        let eps = vec![make_ep(1, 1), make_ep(1, 2), make_ep(1, 3)];
        assert_eq!(format_episode_ranges(&eps), "S01E01-03");
    }

    #[test]
    fn test_format_episode_ranges_with_gaps() {
        let eps = vec![
            make_ep(1, 1),
            make_ep(1, 2),
            make_ep(1, 5),
            make_ep(2, 1),
            make_ep(2, 2),
        ];
        assert_eq!(format_episode_ranges(&eps), "S01E01-02, S01E05, S02E01-02");
    }
}
