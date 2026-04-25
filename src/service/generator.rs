use crate::handler::error::AppError;
use crate::model::GenerateRequest;
use crate::service::format::get_formatter;
use indexmap::IndexMap;
use rand::seq::IndexedRandom;
use rand::RngExt;
use uuid::Uuid;

use chrono::Datelike;
use chrono::Utc;
use serde_json::Value;

pub fn generate_records(
    req: &GenerateRequest,
) -> Result<Vec<IndexMap<String, serde_json::Value>>, AppError> {
    let lang = req.language.clone();
    let lang_l = lang.to_lowercase();

    let mut records = Vec::with_capacity(req.count);
    let mut rng = rand::rng();

    for _ in 0..req.count {
        let mut record = IndexMap::new();

		// As shameless as this may get, I did use AI to fill out this part and not waste time, that goes without saying for the language file (the functions to be more specific that rely on a single one which, I did myself.)
        for (field_name, field_type) in &req.schema {
            let f = field_type.to_lowercase();
            let val: serde_json::Value = match f.as_str() {
                // NAMES
                "name" | "first_name" => {
                    Value::String(crate::service::language::first_name(&lang_l))
                }
                "last_name" => Value::String(crate::service::language::last_name(&lang_l)),
                "prefix" => Value::String(crate::service::language::title(&lang_l)),
                "suffix" => Value::String(crate::service::language::suffix(&lang_l)),
                "title" => Value::String(crate::service::language::name_with_title(&lang_l)),
                "full_name" | "fullname" | "full name" => Value::String(format!(
                    "{} {}",
                    crate::service::language::first_name(&lang_l),
                    crate::service::language::last_name(&lang_l)
                )),

                // INTERNET
                "email" | "free_email" => {
                    Value::String(crate::service::language::free_email(&lang_l))
                }
                "safe_email" => Value::String(crate::service::language::safe_email(&lang_l)),
                "username" => Value::String(crate::service::language::username(&lang_l)),
                "password" => Value::String(crate::service::language::password(&lang_l)),
                "domain" => Value::String(format!(
                    "{}.{}",
                    crate::service::language::word(&lang_l),
                    crate::service::language::domain_suffix(&lang_l)
                )),
                "domain_suffix" => Value::String(crate::service::language::domain_suffix(&lang_l)),
                "ipv4" => Value::String(crate::service::language::ipv4(&lang_l)),
                "ipv6" => Value::String(crate::service::language::ipv6(&lang_l)),
                "mac" => Value::String(crate::service::language::mac(&lang_l)),
                "url" => Value::String(format!(
                    "https://{}.{}",
                    crate::service::language::word(&lang_l),
                    crate::service::language::domain_suffix(&lang_l)
                )),
                "user_agent" => Value::String(crate::service::language::user_agent(&lang_l)),

                // ADDRESSES
                "city" => Value::String(crate::service::language::city_name(&lang_l)),
                "street_name" => Value::String(crate::service::language::street_name(&lang_l)),
                "street_address" => Value::String(format!(
                    "{} {}",
                    crate::service::language::building_number(&lang_l),
                    crate::service::language::street_name(&lang_l)
                )),
                "secondary_address" => {
                    Value::String(crate::service::language::secondary_address(&lang_l))
                }
                "building_number" => {
                    Value::String(crate::service::language::building_number(&lang_l))
                }
                "zip" | "postcode" | "zipcode" => {
                    Value::String(crate::service::language::postcode(&lang_l))
                }
                "state" | "province" => {
                    Value::String(crate::service::language::state_name(&lang_l))
                }
                "state_abbr" => Value::String(crate::service::language::state_abbr(&lang_l)),
                "country" => Value::String(crate::service::language::country_name(&lang_l)),
                "country_code" => Value::String(crate::service::language::country_code(&lang_l)),
                "latitude" => Value::String(crate::service::language::latitude(&lang_l)),
                "longitude" => Value::String(crate::service::language::longitude(&lang_l)),
                "city_prefix" => Value::String(crate::service::language::city_prefix(&lang_l)),
                "city_suffix" => Value::String(crate::service::language::city_suffix(&lang_l)),
                "street_suffix" => Value::String(crate::service::language::street_suffix(&lang_l)),
                "geohash" => Value::String(crate::service::language::geohash(&lang_l)),
                "zip_code" => Value::String(crate::service::language::zip_code(&lang_l)),
                "secondary_address_type" => {
                    Value::String(crate::service::language::secondary_address_type(&lang_l))
                }

                // COMPANIES
                "company_name" => Value::String(crate::service::language::company_name(&lang_l)),
                "company_suffix" => {
                    Value::String(crate::service::language::company_suffix(&lang_l))
                }
                "company buzzword" | "buzzword" => {
                    Value::String(crate::service::language::company_buzzword(&lang_l))
                }
                "company catch_phrase" | "catch_phrase" => {
                    Value::String(crate::service::language::company_catch_phrase(&lang_l))
                }
                "company bs" => Value::String(crate::service::language::company_bs(&lang_l)),
                "company profession" | "profession" => {
                    Value::String(crate::service::language::company_profession(&lang_l))
                }
                "company industry" | "industry" => {
                    Value::String(crate::service::language::company_industry(&lang_l))
                }

                // FINANCE
                "credit_card" => Value::String(crate::service::language::credit_card(&lang_l)),
                "currency_code" => Value::String(crate::service::language::currency_code(&lang_l)),
                "currency_name" => Value::String(crate::service::language::currency_name(&lang_l)),
                "currency_symbol" => {
                    Value::String(crate::service::language::currency_symbol(&lang_l))
                }
                "bic" => Value::String(crate::service::language::bic(&lang_l)),

                // PHONES
                "phone" | "phone_number" => Value::String(crate::service::language::phone(&lang_l)),
                "cell_number" => Value::String(crate::service::language::cell_number(&lang_l)),

                // LOREM (TEXT)
                "word" => Value::String(crate::service::language::word(&lang_l)),
                "words" => Value::String(crate::service::language::lorem_words(&lang_l, 3)),
                "sentence" => {
                    Value::String(crate::service::language::lorem_sentence(&lang_l, 5, 10))
                }
                "sentences" => Value::String(crate::service::language::lorem_sentences(&lang_l, 3)),
                "paragraph" => {
                    Value::String(crate::service::language::lorem_paragraph(&lang_l, 3, 5))
                }
                "paragraphs" => {
                    Value::String(crate::service::language::lorem_paragraphs(&lang_l, 2))
                }

                // DATES, TIMES AND TIMEZONE
                "date" => Value::String(Utc::now().format("%d-%m-%Y").to_string()),
                "time" => Value::String(Utc::now().format("%H:%M:%S").to_string()),
                "time_12h" => Value::String(Utc::now().format("%I:%M:%S %p").to_string()),
                "datetime" => Value::String(Utc::now().to_rfc3339()),
                "iso_time" | "time_rfc3339" => Value::String(Utc::now().to_rfc3339()),
                "iso_datetime" | "datetime_rfc3339" => Value::String(Utc::now().to_rfc3339()),
                "unix_time" => Value::Number(serde_json::Number::from(Utc::now().timestamp())),
                "year" => Value::Number(serde_json::Number::from(Utc::now().year())),
                "month" => Value::Number(serde_json::Number::from(Utc::now().month())),
                "day" => Value::Number(serde_json::Number::from(Utc::now().day())),
                "time_zone" => Value::String(crate::service::language::time_zone(&lang_l)),

                // COLORS
                "color_hex" => Value::String(crate::service::language::hex_color(&lang_l)),
                "color_rgb" => Value::String(crate::service::language::rgb_color(&lang_l)),
                "color_rgba" => Value::String(crate::service::language::rgba_color(&lang_l)),
                "color_hsl" => Value::String(crate::service::language::hsl_color(&lang_l)),
                "color_hsla" => Value::String(crate::service::language::hsla_color(&lang_l)),
                "color" => Value::String(crate::service::language::color(&lang_l)),

                // BARCODE
                "isin" => Value::String(crate::service::language::isin(&lang_l)),
                "isbn" => Value::String(crate::service::language::isbn(&lang_l)),
                "isbn10" => Value::String(crate::service::language::isbn10(&lang_l)),
                "isbn13" => Value::String(crate::service::language::isbn13(&lang_l)),

                // SYSTEM & MISC
                "uuid" => Value::String(Uuid::new_v4().to_string()),
                "boolean" | "bool" => Value::Bool(rng.random_bool(0.5)),
                "file_name" => Value::String(crate::service::language::file_name(&lang_l)),
                "file_extension" => {
                    Value::String(crate::service::language::file_extension(&lang_l))
                }
                "file_path" => Value::String(crate::service::language::file_path(&lang_l)),
                "dir_path" => Value::String(crate::service::language::dir_path(&lang_l)),
                "mime_type" => Value::String(crate::service::language::mime_type(&lang_l)),
                "semver" => Value::String(crate::service::language::semver(&lang_l)),
                "semver_stable" => Value::String(crate::service::language::semver_stable(&lang_l)),
                "semver_unstable" => {
                    Value::String(crate::service::language::semver_unstable(&lang_l))
                }
                "free_email_provider" => {
                    Value::String(crate::service::language::free_email_provider(&lang_l))
                }

                // DYNAMIC PARAMS
                s if s.starts_with("password:") => {
                    let args = get_args(s, "password:").unwrap_or("8,16");
                    let parts: Vec<&str> = args.splitn(3, ',').collect();
                    let min: usize = parts.get(0).and_then(|p| p.parse().ok()).unwrap_or(8);
                    let max: usize = parts.get(1).and_then(|p| p.parse().ok()).unwrap_or(16);
                    let opts: Option<&str> = parts.get(2).map(|s| *s).filter(|s| !s.is_empty());
                    Value::String(crate::service::language::password_with_options(
                        &lang_l, min, max, opts,
                    ))
                }
                s if s.starts_with("words:") => {
                    let args = get_args(s, "words:").unwrap_or("3");
                    let count: usize = args.parse().unwrap_or(3);
                    Value::String(crate::service::language::lorem_words(&lang_l, count))
                }
                s if s.starts_with("sentence:") => {
                    let args = get_args(s, "sentence:").unwrap_or("5,10");
                    let parts: Vec<&str> = args.split(',').collect();
                    let min: usize = parts.get(0).and_then(|p| p.parse().ok()).unwrap_or(5);
                    let max: usize = parts.get(1).and_then(|p| p.parse().ok()).unwrap_or(10);
                    Value::String(crate::service::language::lorem_sentence(&lang_l, min, max))
                }
                s if s.starts_with("sentences:") => {
                    let args = get_args(s, "sentences:").unwrap_or("3");
                    let count: usize = args.parse().unwrap_or(3);
                    Value::String(crate::service::language::lorem_sentences(&lang_l, count))
                }
                s if s.starts_with("paragraph:") => {
                    let args = get_args(s, "paragraph:").unwrap_or("3,5");
                    let parts: Vec<&str> = args.split(',').collect();
                    let min: usize = parts.get(0).and_then(|p| p.parse().ok()).unwrap_or(3);
                    let max: usize = parts.get(1).and_then(|p| p.parse().ok()).unwrap_or(5);
                    Value::String(crate::service::language::lorem_paragraph(&lang_l, min, max))
                }
                s if s.starts_with("paragraphs:") => {
                    let args = get_args(s, "paragraphs:").unwrap_or("2");
                    let count: usize = args.parse().unwrap_or(2);
                    Value::String(crate::service::language::lorem_paragraphs(&lang_l, count))
                }
                s if s.starts_with("date:") => {
                    let args = get_args(s, "date:").unwrap_or("%d-%m-%Y");
                    Value::String(Utc::now().format(args).to_string())
                }
                s if s.starts_with("time:") => {
                    let args = get_args(s, "time:").unwrap_or("%H:%M:%S");
                    Value::String(Utc::now().format(args).to_string())
                }
                s if s.starts_with("time_12h:") => {
                    let args = get_args(s, "time_12h:").unwrap_or("%I:%M:%S %p");
                    Value::String(Utc::now().format(args).to_string())
                }
                s if s.starts_with("datetime:") => {
                    let args = get_args(s, "datetime:").unwrap_or("%+");
                    Value::String(Utc::now().format(args).to_string())
                }
                s if s.starts_with("random_int:") => {
                    let args = get_args(s, "random_int:").unwrap_or("0,100");
                    let parts: Vec<&str> = args.split(',').collect();
                    let min: i64 = parts.get(0).unwrap_or(&"0").parse().unwrap_or(0);
                    let max: i64 = parts.get(1).unwrap_or(&"100").parse().unwrap_or(100);
                    Value::Number(serde_json::Number::from(rng.random_range(min..=max)))
                }
                s if s.starts_with("random_float:") => {
                    let args = get_args(s, "random_float:").unwrap_or("0.0,100.0");
                    let parts: Vec<&str> = args.split(',').collect();
                    let min: f64 = parts.get(0).unwrap_or(&"0.0").parse().unwrap_or(0.0);
                    let max: f64 = parts.get(1).unwrap_or(&"100.0").parse().unwrap_or(100.0);
                    let valf: f64 = rng.random_range(min..=max);
                    serde_json::json!(valf)
                }
                s if s.starts_with("pick:") => {
                    let args = get_args(s, "pick:").unwrap_or("");
                    let options: Vec<&str> = args.split(',').collect();
                    Value::String(options.choose(&mut rng).unwrap_or(&"").to_string())
                }
                s if s.starts_with("lorem_words:") => {
                    let count: usize = get_args(s, "lorem_words:")
                        .unwrap_or("3")
                        .parse()
                        .unwrap_or(3);
                    let s = crate::service::language::lorem_words(&lang_l, count);
                    Value::String(s)
                }

                _ => Value::String(format!("UNKNOWN_TYPE:{}", field_type)),
            };
            record.insert(field_name.clone(), val);
        }
        records.push(record);
    }
    Ok(records)
}

fn get_args<'a>(field: &'a str, prefix: &str) -> Option<&'a str> {
    field.strip_prefix(prefix)
}

pub fn format_output(
    records: &Vec<IndexMap<String, serde_json::Value>>,
    format: &str,
) -> Result<(String, String), AppError> {
    let formatter = get_formatter(format)?;
    let content_type = formatter.content_type().to_string();
    let body = formatter.format(records)?;

    Ok((body, content_type))
}
