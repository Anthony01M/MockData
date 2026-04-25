use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GenerateRequest {
    pub schema: IndexMap<String, String>,
    #[serde(default = "default_count")]
    pub count: usize,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_locale")]
    pub language: String,
}

fn default_count() -> usize {
    10
}
fn default_format() -> String {
    "json".to_string()
}
fn default_locale() -> String {
    "en_US".to_string()
}
