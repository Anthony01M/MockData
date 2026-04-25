use indexmap::IndexMap;

use super::OutputFormatter;
use crate::handler::error::AppError;

pub struct HtmlFormatter;

impl OutputFormatter for HtmlFormatter {
    fn format(
        &self,
        records: &Vec<IndexMap<String, serde_json::Value>>,
    ) -> Result<String, AppError> {
        if records.is_empty() {
            return Ok(String::from("<table></table>"));
        }

        let mut html = String::from("<table border='1' style='border-collapse: collapse; font-family: sans-serif;'>\n  <thead>\n    <tr style='background-color: #f2f2f2;'>\n");

        for key in records[0].keys() {
            html.push_str(&format!(
                "      <th style='padding: 8px; text-align: left;'>{}</th>\n",
                key
            ));
        }
        html.push_str("    </tr>\n  </thead>\n  <tbody>\n");

        for record in records {
            html.push_str("    <tr>\n");
            for value in record.values() {
                let raw_value = match value {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    serde_json::Value::Null => String::from(""),
                    _ => value.to_string(),
                };
                html.push_str(&format!(
                    "      <td style='padding: 8px;'>{}</td>\n",
                    raw_value
                ));
            }
            html.push_str("    </tr>\n");
        }

        html.push_str("  </tbody>\n</table>");
        Ok(html)
    }

    fn content_type(&self) -> &str {
        "text/html"
    }
}
