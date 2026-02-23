use regex::Regex;
use std::collections::BTreeMap;

use crate::models::show::{NetworkGroups, Show};
use crate::utils::date::convert_time_to_minutes;

/// Strip country code suffix like " (US)" from a network name for grouping.
pub fn strip_country_code(network: &str) -> String {
    let re = Regex::new(r" \([A-Z]{2}\)$").unwrap();
    re.replace(network, "").to_string()
}

/// Group shows by their network name (country codes stripped).
pub fn group_by_network(shows: &[Show]) -> NetworkGroups {
    let mut groups: BTreeMap<String, Vec<Show>> = BTreeMap::new();
    for show in shows {
        let network_name = strip_country_code(&show.network);
        groups
            .entry(if network_name.is_empty() {
                "Unknown Network".to_string()
            } else {
                network_name
            })
            .or_default()
            .push(show.clone());
    }
    groups
}

/// Compare two shows by season then episode number.
fn compare_episodes(a: &Show, b: &Show) -> std::cmp::Ordering {
    a.season.cmp(&b.season).then(a.number.cmp(&b.number))
}

/// Sort shows by airtime, then by name, then by episode.
/// Matches the TS sortShowsByTime logic.
pub fn sort_shows_by_time(shows: &mut [Show]) {
    shows.sort_by(|a, b| {
        let a_time = a.airtime.as_deref().filter(|s| !s.is_empty());
        let b_time = b.airtime.as_deref().filter(|s| !s.is_empty());

        match (a_time, b_time) {
            (Some(at), Some(bt)) => {
                let a_min = convert_time_to_minutes(at);
                let b_min = convert_time_to_minutes(bt);
                if a_min != b_min {
                    return a_min.cmp(&b_min);
                }
                if a.name != b.name {
                    return a.name.cmp(&b.name);
                }
                compare_episodes(a, b)
            }
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => {
                if a.name != b.name {
                    a.name.cmp(&b.name)
                } else {
                    compare_episodes(a, b)
                }
            }
        }
    });
}

/// Group shows within a network by show ID.
pub fn group_by_show_id(shows: &[Show]) -> BTreeMap<String, Vec<Show>> {
    let mut groups: BTreeMap<String, Vec<Show>> = BTreeMap::new();
    for show in shows {
        groups
            .entry(show.id.to_string())
            .or_default()
            .push(show.clone());
    }
    groups
}

/// Check if all shows have no airtime.
pub fn all_no_airtime(shows: &[Show]) -> bool {
    shows
        .iter()
        .all(|s| s.airtime.as_deref().is_none_or(|a| a.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_show(name: &str, network: &str, airtime: Option<&str>) -> Show {
        Show {
            id: 1,
            name: name.to_string(),
            show_type: "Scripted".to_string(),
            language: None,
            genres: vec![],
            network: network.to_string(),
            summary: None,
            airtime: airtime.map(|s| s.to_string()),
            season: 1,
            number: 1,
        }
    }

    #[test]
    fn test_strip_country_code() {
        assert_eq!(strip_country_code("HBO (US)"), "HBO");
        assert_eq!(strip_country_code("Netflix"), "Netflix");
        assert_eq!(strip_country_code("BBC One (GB)"), "BBC One");
    }

    #[test]
    fn test_group_by_network() {
        let shows = vec![
            make_show("A", "HBO (US)", Some("21:00")),
            make_show("B", "HBO (US)", Some("22:00")),
            make_show("C", "Netflix", None),
        ];
        let groups = group_by_network(&shows);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["HBO"].len(), 2);
        assert_eq!(groups["Netflix"].len(), 1);
    }

    #[test]
    fn test_sort_shows_by_time() {
        let mut shows = vec![
            make_show("Later", "HBO", Some("22:00")),
            make_show("Earlier", "HBO", Some("20:00")),
            make_show("Streaming", "Netflix", None),
        ];
        sort_shows_by_time(&mut shows);
        assert_eq!(shows[0].name, "Earlier");
        assert_eq!(shows[1].name, "Later");
        assert_eq!(shows[2].name, "Streaming");
    }
}
