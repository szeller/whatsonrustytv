use serde::Deserialize;

const BASE_URL: &str = "https://api.tvmaze.com";

/// Build the URL for the network (broadcast) schedule endpoint.
pub fn network_schedule_url(date: &str, country: &str) -> String {
    format!("{BASE_URL}/schedule?date={date}&country={country}")
}

/// Build the URL for the web (streaming) schedule endpoint.
pub fn web_schedule_url(date: &str) -> String {
    format!("{BASE_URL}/schedule/web?date={date}")
}

// --- Raw API response types ---

#[derive(Debug, Deserialize)]
pub struct TvMazeCountry {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct TvMazeNetwork {
    pub name: String,
    pub country: Option<TvMazeCountry>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TvMazeShowDetails {
    pub id: Option<i64>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub show_type: Option<String>,
    pub language: Option<String>,
    #[serde(default)]
    pub genres: Option<Vec<String>>,
    pub network: Option<TvMazeNetwork>,
    pub web_channel: Option<TvMazeNetwork>,
    pub summary: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct EmbeddedShow {
    pub show: TvMazeShowDetails,
}

/// A single schedule item from the TVMaze API.
/// Works for both network and web schedule endpoints.
#[derive(Debug, Deserialize)]
pub struct ScheduleItem {
    #[allow(dead_code)]
    pub id: i64,
    pub airtime: Option<String>,
    pub season: Option<serde_json::Value>,
    pub number: Option<serde_json::Value>,
    pub show: Option<TvMazeShowDetails>,
    #[serde(rename = "_embedded")]
    pub embedded: Option<EmbeddedShow>,
}
