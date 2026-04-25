pub struct Config {
    pub max_daily_rows: usize,
    pub redis_url: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            max_daily_rows: std::env::var("MAX_DAILY_ROWS")
                .unwrap_or_else(|_| "10000".to_string())
                .parse()
                .unwrap_or(10000),
            redis_url: std::env::var("REDIS_URL").unwrap_or_default(),
            port: std::env::var("PORT")
                .expect("PORT environment variable is required")
                .parse()
                .expect("Invalid PORT value"),
        }
    }
}
