use indexmap::IndexMap;

use super::OutputFormatter;
use crate::handler::error::AppError;

pub struct XmlFormatter;

impl OutputFormatter for XmlFormatter {
    fn format(
        &self,
        records: &Vec<IndexMap<String, serde_json::Value>>,
    ) -> Result<String, AppError> {
        let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<records>\n");

        for record in records {
            xml.push_str("  <record>\n");
            for (key, value) in record {
                let raw_value = match value {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    serde_json::Value::Null => String::from(""),
                    _ => value.to_string(),
                };

                let safe_value = raw_value
                    .to_string()
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                xml.push_str(&format!("    <{}>{}</{}>\n", key, safe_value, key));
            }
            xml.push_str("  </record>\n");
        }

        xml.push_str("</records>");
        Ok(xml)
    }

    fn content_type(&self) -> &str {
        "application/xml"
    }
}
