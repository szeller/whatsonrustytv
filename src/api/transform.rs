use crate::api::tvmaze::{ScheduleItem, TvMazeNetwork, TvMazeShowDetails};
use crate::models::show::Show;

/// Extract a numeric value from a serde_json::Value (handles both Number and String).
fn value_to_i32(val: &serde_json::Value) -> i32 {
    match val {
        serde_json::Value::Number(n) => n.as_i64().unwrap_or(0) as i32,
        serde_json::Value::String(s) => s.parse::<i32>().unwrap_or(0),
        _ => 0,
    }
}

/// Format a network name with optional country code.
/// e.g., "HBO" + country "US" -> "HBO (US)", "Netflix" + no country -> "Netflix"
fn format_network_name(
    network: Option<&TvMazeNetwork>,
    web_channel: Option<&TvMazeNetwork>,
) -> String {
    if let Some(net) = network {
        if let Some(ref country) = net.country {
            return format!("{} ({})", net.name, country.code);
        }
        return net.name.clone();
    }

    if let Some(wc) = web_channel {
        if let Some(ref country) = wc.country {
            return format!("{} ({})", wc.name, country.code);
        }
        return wc.name.clone();
    }

    "Unknown Network".to_string()
}

/// Transform a raw TVMaze schedule item into a domain Show.
pub fn transform_schedule_item(item: &ScheduleItem) -> Option<Show> {
    // Determine the show details: web items use _embedded.show, network items use .show
    let show_details: &TvMazeShowDetails = if let Some(ref embedded) = item.embedded {
        &embedded.show
    } else {
        item.show.as_ref()?
    };

    let id = show_details.id.unwrap_or(0);
    let name = show_details
        .name
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("Unknown Show")
        .to_string();
    let show_type = show_details
        .show_type
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("unknown")
        .to_string();
    let language = show_details
        .language
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let genres = show_details.genres.clone().unwrap_or_default();
    let summary = show_details
        .summary
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let network = format_network_name(
        show_details.network.as_ref(),
        show_details.web_channel.as_ref(),
    );

    let airtime = item
        .airtime
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let season = item.season.as_ref().map(value_to_i32).unwrap_or(0);
    let number = item.number.as_ref().map(value_to_i32).unwrap_or(0);

    Some(Show {
        id,
        name,
        show_type,
        language,
        genres,
        network,
        summary,
        airtime,
        season,
        number,
    })
}

/// Transform a list of raw schedule items into domain Shows.
pub fn transform_schedule(items: &[ScheduleItem]) -> Vec<Show> {
    items.iter().filter_map(transform_schedule_item).collect()
}
