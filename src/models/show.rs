use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Domain model for a TV show episode.
/// Maps from the unified representation after transforming TVMaze API responses.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Show {
    pub id: i64,
    pub name: String,
    #[serde(rename = "type")]
    pub show_type: String,
    pub language: Option<String>,
    pub genres: Vec<String>,
    pub network: String,
    pub summary: Option<String>,
    pub airtime: Option<String>,
    pub season: i32,
    pub number: i32,
}

/// Shows grouped by network name, sorted alphabetically by key.
pub type NetworkGroups = BTreeMap<String, Vec<Show>>;
