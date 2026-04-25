use indexmap::IndexMap;

use super::OutputFormatter;
use crate::handler::error::AppError;

pub struct CsvFormatter;

impl OutputFormatter for CsvFormatter {
    fn format(
        &self,
        records: &Vec<IndexMap<String, serde_json::Value>>,
    ) -> Result<String, AppError> {
        if records.is_empty() {
            return Ok(String::new());
        }

        let mut wtr = csv::Writer::from_writer(vec![]);

        let headers: Vec<String> = records[0].keys().cloned().collect();
        wtr.write_record(&headers)
            .map_err(|e| AppError::Serialization(e.to_string()))?;

        for record in records {
            let row: Vec<String> = headers
                .iter()
                .map(|h| {
                    record
                        .get(h)
                        .map(|v| match v {
                            serde_json::Value::String(s) => s.clone(),
                            serde_json::Value::Number(n) => n.to_string(),
                            serde_json::Value::Bool(b) => b.to_string(),
                            serde_json::Value::Null => String::new(),
                            _ => v.to_string(),
                        })
                        .unwrap_or_default()
                })
                .collect();

            wtr.write_record(&row)
                .map_err(|e| AppError::Serialization(e.to_string()))?;
        }

        String::from_utf8(
            wtr.into_inner()
                .map_err(|e| AppError::Serialization(e.to_string()))?,
        )
        .map_err(|e| AppError::Serialization(e.to_string()))
    }

    fn content_type(&self) -> &str {
        "text/csv"
    }
}
