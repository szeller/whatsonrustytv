/// Options for fetching and filtering TV shows.
#[derive(Debug, Clone)]
pub struct ShowOptions {
    pub date: String,
    pub country: String,
    #[allow(dead_code)]
    pub timezone: Option<String>,
    pub types: Vec<String>,
    pub networks: Vec<String>,
    pub genres: Vec<String>,
    pub languages: Vec<String>,
    pub min_airtime: Option<String>,
    pub exclude_show_names: Vec<String>,
}
