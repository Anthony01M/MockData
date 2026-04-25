use indexmap::IndexMap;

use super::OutputFormatter;
use crate::handler::error::AppError;

pub struct JsonFormatter;

impl OutputFormatter for JsonFormatter {
    fn format(
        &self,
        records: &Vec<IndexMap<String, serde_json::Value>>,
    ) -> Result<String, AppError> {
        serde_json::to_string(&records).map_err(|e| AppError::Serialization(e.to_string()))
    }

    fn content_type(&self) -> &str {
        "application/json"
    }
}
