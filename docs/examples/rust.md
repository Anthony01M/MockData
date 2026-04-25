# Rust
## reqwest (Async)
Using the `reqwest` crate with `tokio` to send an asynchronous JSON `POST /generate` request. Requires `reqwest` with the `json` feature and `serde_json`.

*(Add to `Cargo.toml`: `reqwest = { version = "0.11", features = ["json"] }`, `tokio = { version = "1", features = ["full"] }`, `serde_json = "1.0"`)*

```rust
use reqwest;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    
    let response = client
        .post("http://localhost:PORT/generate")
        .json(&json!({
            "schema": {
                "name": "full_name",
                "email": "email"
            },
            "count": 2,
            "format": "json",
            "language": "en_US"
        }))
        .send()
        .await?;

    // Handle Rate Limiting
    if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        let retry_after = response.headers()
            .get("Retry-After")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown");
        eprintln!("Rate limit exceeded. Try again in {} seconds.", retry_after);
        return Ok(());
    }

    if response.status().is_success() {
        let remaining = response.headers()
            .get("X-RateLimit-Remaining")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown");
            
        println!("Quota remaining: {} rows", remaining);
        
        let data = response.text().await?;
        println!("Generated Data: {}", data);
    } else {
        eprintln!("HTTP error! Status: {}", response.status());
    }

    Ok(())
}
```