pub mod csv;
pub mod html;
pub mod json;
pub mod xml;

use indexmap::IndexMap;

use crate::handler::error::AppError;

pub trait OutputFormatter: Send + Sync {
    fn format(
        &self,
        records: &Vec<IndexMap<String, serde_json::Value>>,
    ) -> Result<String, AppError>;

    fn content_type(&self) -> &str;
}

pub fn get_formatter(format: &str) -> Result<Box<dyn OutputFormatter>, AppError> {
    match format.to_lowercase().as_str() {
        "json" => Ok(Box::new(json::JsonFormatter)),
        "csv" => Ok(Box::new(csv::CsvFormatter)),
        "xml" => Ok(Box::new(xml::XmlFormatter)),
        "html" => Ok(Box::new(html::HtmlFormatter)),
        _ => Err(AppError::BadRequest(format!(
            "Unsupported format: '{}'. Supported: json, csv, xml, html",
            format
        ))),
    }
}
