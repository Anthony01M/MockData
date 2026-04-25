use crate::handler::error::AppError;
use axum::http::HeaderMap;
use fake::locales::*;
use fake::Fake;
use rand::seq::IndexedRandom;
use rand::RngExt;

pub fn normalize_locale(s: &str) -> String {
    s.trim().to_lowercase().replace('-', "_")
}

pub fn preferred_locale_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get("accept-language")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|t| {
            let primary = t.split(';').next().unwrap_or(t).trim();
            normalize_locale(primary)
        })
}

macro_rules! fake_by_locale {
    ($lang:expr, $raw_faker:path) => {{
        let l = $lang.to_lowercase();
        match () {
            _ if l.starts_with("fr") => $raw_faker(FR_FR).fake(),
            _ if l.starts_with("zh") && l.contains("tw") => $raw_faker(ZH_TW).fake(),
            _ if l.starts_with("zh") => $raw_faker(ZH_CN).fake(),
            _ if l.starts_with("ja") => $raw_faker(JA_JP).fake(),
            _ if l.starts_with("ar") => $raw_faker(AR_SA).fake(),
            _ if l.starts_with("pt") && l.contains("br") => $raw_faker(PT_BR).fake(),
            _ if l.starts_with("pt") => $raw_faker(PT_PT).fake(),
            _ if l.starts_with("de") => $raw_faker(DE_DE).fake(),
            _ if l.starts_with("it") => $raw_faker(IT_IT).fake(),
            _ if l.starts_with("cy") => $raw_faker(CY_GB).fake(),
            _ if l.starts_with("nl") => $raw_faker(NL_NL).fake(),
            _ if l.starts_with("tr") => $raw_faker(TR_TR).fake(),
            _ if l.starts_with("fa") => $raw_faker(FA_IR).fake(),
            _ => $raw_faker(EN).fake(),
        }
    }};
    ($lang:expr, $raw_faker:path, $args:expr) => {{
        let l = $lang.to_lowercase();
        match () {
            _ if l.starts_with("fr") => $raw_faker(FR_FR, $args).fake(),
            _ if l.starts_with("zh") && l.contains("tw") => $raw_faker(ZH_TW, $args).fake(),
            _ if l.starts_with("zh") => $raw_faker(ZH_CN, $args).fake(),
            _ if l.starts_with("ja") => $raw_faker(JA_JP, $args).fake(),
            _ if l.starts_with("ar") => $raw_faker(AR_SA, $args).fake(),
            _ if l.starts_with("pt") && l.contains("br") => $raw_faker(PT_BR, $args).fake(),
            _ if l.starts_with("pt") => $raw_faker(PT_PT, $args).fake(),
            _ if l.starts_with("de") => $raw_faker(DE_DE, $args).fake(),
            _ if l.starts_with("it") => $raw_faker(IT_IT, $args).fake(),
            _ if l.starts_with("cy") => $raw_faker(CY_GB, $args).fake(),
            _ if l.starts_with("nl") => $raw_faker(NL_NL, $args).fake(),
            _ if l.starts_with("tr") => $raw_faker(TR_TR, $args).fake(),
            _ if l.starts_with("fa") => $raw_faker(FA_IR, $args).fake(),
            _ => $raw_faker(EN, $args).fake(),
        }
    }};
}

pub fn localize_app_error(err: &AppError, lang: &str) -> serde_json::Value {
    let l = lang.to_lowercase();
    let msg = match err {
        AppError::BadRequest(s) => match () {
            _ if l.starts_with("fr") => format!("Requête invalide: {}", s),
            _ if l.starts_with("zh") && l.contains("tw") => format!("錯誤的請求: {}", s),
            _ if l.starts_with("zh") => format!("错误的请求: {}", s),
            _ if l.starts_with("ja") => format!("不正なリクエスト: {}", s),
            _ if l.starts_with("ar") => format!("طلب غير صالح: {}", s),
            _ if l.starts_with("pt") && l.contains("br") => format!("Requisição inválida: {}", s),
            _ if l.starts_with("pt") => format!("Requisição inválida: {}", s),
            _ if l.starts_with("de") => format!("Ungültige Anfrage: {}", s),
            _ if l.starts_with("it") => format!("Richiesta non valida: {}", s),
            _ if l.starts_with("cy") => format!("Cais Anghywir: {}", s),
            _ if l.starts_with("nl") => format!("Ongeldige aanvraag: {}", s),
            _ if l.starts_with("tr") => format!("Geçersiz istek: {}", s),
            _ if l.starts_with("fa") => format!("درخواست نامعتبر: {}", s),
            _ => format!("Bad Request: {}", s),
        },
        AppError::RateLimitExceeded => match () {
            _ if l.starts_with("fr") => "Limite quotidienne dépassée".to_string(),
            _ if l.starts_with("zh") && l.contains("tw") => "每日行數限制已超過".to_string(),
            _ if l.starts_with("zh") => "每日行数限制已超过".to_string(),
            _ if l.starts_with("ja") => "日々の行数制限を超えました".to_string(),
            _ if l.starts_with("ar") => "تم تجاوز الحد اليومي للصفوف".to_string(),
            _ if l.starts_with("pt") && l.contains("br") => {
                "Limite diário de linhas excedido".to_string()
            }
            _ if l.starts_with("pt") => "Limite diário de linhas excedido".to_string(),
            _ if l.starts_with("de") => "Tägliche Zeilengrenze überschritten".to_string(),
            _ if l.starts_with("it") => "Limite giornaliero di righe superato".to_string(),
            _ if l.starts_with("cy") => "Terfyn y rhesiwr y ddiwrnod wedi'i drosio".to_string(),
            _ if l.starts_with("nl") => "Dagelijkse rijlimiet overschreden".to_string(),
            _ if l.starts_with("tr") => "Günlük satır limiti aşıldı".to_string(),
            _ if l.starts_with("fa") => "محدودیت روزانه ردیف به اتمام رسیده است".to_string(),
            _ => "Daily row limit exceeded.".to_string(),
        },
        AppError::Serialization(s) => match () {
            _ if l.starts_with("fr") => format!("Erreur de sérialisation: {}", s),
            _ if l.starts_with("zh") && l.contains("tw") => format!("序列化錯誤: {}", s),
            _ if l.starts_with("zh") => format!("序列化错误: {}", s),
            _ if l.starts_with("ja") => format!("シリアライズエラー: {}", s),
            _ if l.starts_with("ar") => format!("خطأ في التسلسل: {}", s),
            _ if l.starts_with("pt") && l.contains("br") => format!("Erro de serialização: {}", s),
            _ if l.starts_with("pt") => format!("Erro de serialização: {}", s),
            _ if l.starts_with("de") => format!("Serialisierungsfehler: {}", s),
            _ if l.starts_with("it") => format!("Errore di serializzazione: {}", s),
            _ if l.starts_with("cy") => format!("Gwall Seryddu: {}", s),
            _ if l.starts_with("nl") => format!("Serialisatiefout: {}", s),
            _ if l.starts_with("tr") => format!("Seralleştirme Hatası: {}", s),
            _ if l.starts_with("fa") => format!("خطای سریالیزه کردن: {}", s),
            _ => format!("Serialization Error: {}", s),
        },
        AppError::Cache(s) => match () {
            _ if l.starts_with("fr") => format!("Erreur de cache: {}", s),
            _ if l.starts_with("zh") && l.contains("tw") => format!("快取錯誤: {}", s),
            _ if l.starts_with("zh") => format!("缓存错误: {}", s),
            _ if l.starts_with("ja") => format!("キャッシュエラー: {}", s),
            _ if l.starts_with("ar") => format!("خطأ في التخزين المؤقت: {}", s),
            _ if l.starts_with("pt") && l.contains("br") => format!("Erro de cache: {}", s),
            _ if l.starts_with("pt") => format!("Erro de cache: {}", s),
            _ if l.starts_with("de") => format!("Cache-Fehler: {}", s),
            _ if l.starts_with("it") => format!("Errore di cache: {}", s),
            _ if l.starts_with("cy") => format!("Gwall Cwrs: {}", s),
            _ if l.starts_with("nl") => format!("Cachefout: {}", s),
            _ if l.starts_with("tr") => format!("Önbellek Hatası: {}", s),
            _ if l.starts_with("fa") => format!("خطای کش: {}", s),
            _ => format!("Cache Error: {}", s),
        },
    };
    serde_json::json!({"error": msg})
}

pub fn first_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::name::raw::FirstName)
}

pub fn last_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::name::raw::LastName)
}

pub fn name_with_title(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::name::raw::NameWithTitle)
}

pub fn title(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::name::raw::Title)
}

pub fn suffix(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::name::raw::Suffix)
}

pub fn city_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::CityName)
}

pub fn street_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::StreetName)
}

pub fn building_number(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::BuildingNumber)
}

pub fn secondary_address(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::SecondaryAddress)
}

pub fn postcode(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::PostCode)
}

pub fn state_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::StateName)
}

pub fn state_abbr(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::StateAbbr)
}

pub fn country_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::CountryName)
}

pub fn country_code(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::CountryCode)
}

pub fn latitude(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::Latitude)
}

pub fn longitude(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::Longitude)
}

pub fn city_prefix(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::CityPrefix)
}

pub fn city_suffix(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::CitySuffix)
}

pub fn street_suffix(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::StreetSuffix)
}

pub fn time_zone(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::address::raw::TimeZone)
}

pub fn company_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::company::raw::CompanyName)
}

pub fn company_suffix(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::company::raw::CompanySuffix)
}

pub fn company_buzzword(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::company::raw::Buzzword)
}

pub fn company_catch_phrase(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::company::raw::CatchPhrase)
}

pub fn company_bs(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::company::raw::Bs)
}

pub fn company_profession(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::company::raw::Profession)
}

pub fn company_industry(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::company::raw::Industry)
}

pub fn domain_suffix(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::DomainSuffix)
}

pub fn free_email(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::FreeEmail)
}

pub fn safe_email(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::SafeEmail)
}

pub fn username(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::Username)
}

pub fn free_email_provider(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::FreeEmailProvider)
}

pub fn ipv4(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::IPv4)
}

pub fn ipv6(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::IPv6)
}

pub fn mac(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::MACAddress)
}

pub fn user_agent(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::UserAgent)
}

pub fn phone(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::phone_number::raw::PhoneNumber)
}

pub fn cell_number(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::phone_number::raw::CellNumber)
}

pub fn credit_card(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::creditcard::raw::CreditCardNumber)
}

pub fn word(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::lorem::raw::Word)
}

pub fn lorem_words(lang: &str, count: usize) -> String {
    let words: Vec<String> = fake_by_locale!(lang, fake::faker::lorem::raw::Words, count..count);
    words.join(" ")
}

pub fn lorem_sentence(lang: &str, min: usize, max: usize) -> String {
    fake_by_locale!(lang, fake::faker::lorem::raw::Sentence, min..max)
}

pub fn lorem_sentences(lang: &str, count: usize) -> String {
    let s: Vec<String> = fake_by_locale!(lang, fake::faker::lorem::raw::Sentences, count..count);
    s.join(" ")
}

pub fn lorem_paragraph(lang: &str, min: usize, max: usize) -> String {
    fake_by_locale!(lang, fake::faker::lorem::raw::Paragraph, min..max)
}

pub fn lorem_paragraphs(lang: &str, count: usize) -> String {
    let p: Vec<String> = fake_by_locale!(lang, fake::faker::lorem::raw::Paragraphs, count..count);
    p.join("\n\n")
}

pub fn password(lang: &str) -> String {
    password_with_range(lang, 8, 16)
}

pub fn password_with_range(lang: &str, min: usize, max: usize) -> String {
    fake_by_locale!(lang, fake::faker::internet::raw::Password, min..max)
}

pub fn password_with_options(lang: &str, min: usize, max: usize, options: Option<&str>) -> String {
    if let Some(opts) = options {
        let o = opts.to_lowercase();
        let mut charset = String::new();
        if o.contains("lower") || o.contains("alpha") || o.contains("letters") {
            charset.push_str("abcdefghijklmnopqrstuvwxyz");
        }
        if o.contains("upper") || o.contains("alpha") || o.contains("letters") {
            charset.push_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
        }
        if o.contains("num") || o.contains("digit") || o.contains("number") {
            charset.push_str("0123456789");
        }
        if o.contains("sym") || o.contains("symbol") || o.contains("symbols") {
            charset.push_str("!@#$%^&*()-_=+[]{};:,.<>/?|\\");
        }
        if charset.is_empty() {
            return password_with_range(lang, min, max);
        }
        let mut rng = rand::rng();
        let len = if max <= min {
            min
        } else {
            rng.random_range(min..=max)
        };
        let cs: Vec<char> = charset.chars().collect();
        (0..len).map(|_| *cs.choose(&mut rng).unwrap()).collect()
    } else {
        password_with_range(lang, min, max)
    }
}

pub fn isbn10(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::barcode::raw::Isbn10)
}

pub fn isbn13(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::barcode::raw::Isbn13)
}

pub fn isbn(lang: &str) -> String {
    isbn13(lang)
}

pub fn file_path(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::filesystem::raw::FilePath)
}

pub fn file_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::filesystem::raw::FileName)
}

pub fn file_extension(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::filesystem::raw::FileExtension)
}

pub fn dir_path(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::filesystem::raw::DirPath)
}

pub fn mime_type(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::filesystem::raw::MimeType)
}

pub fn semver(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::filesystem::raw::Semver)
}

pub fn semver_stable(lang: &str) -> String {
    semver(lang)
}

pub fn semver_unstable(lang: &str) -> String {
    semver(lang)
}

pub fn currency_code(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::currency::raw::CurrencyCode)
}

pub fn currency_name(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::currency::raw::CurrencyName)
}

pub fn currency_symbol(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::currency::raw::CurrencySymbol)
}

pub fn bic(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::finance::raw::Bic)
}

pub fn isin(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::finance::raw::Isin)
}

pub fn hex_color(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::color::raw::HexColor)
}

pub fn rgb_color(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::color::raw::RgbColor)
}

pub fn rgba_color(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::color::raw::RgbaColor)
}

pub fn hsl_color(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::color::raw::HslColor)
}

pub fn hsla_color(lang: &str) -> String {
    fake_by_locale!(lang, fake::faker::color::raw::HslaColor)
}

pub fn color(lang: &str) -> String {
    hex_color(lang)
}

pub fn secondary_address_type(lang: &str) -> String {
    secondary_address(lang)
}

pub fn zip_code(lang: &str) -> String {
    postcode(lang)
}

pub fn geohash(lang: &str) -> String {
    format!("{},{}", latitude(lang), longitude(lang))
}
