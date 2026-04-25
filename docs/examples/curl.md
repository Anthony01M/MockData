# curl
## Standard curl
A simple example using `curl` to call the `POST /generate` endpoint. The JSON payload is formatted across multiple lines for readability.

```bash
curl -X POST http://localhost:PORT/generate \
  -H 'Content-Type: application/json' \
  -d '{
    "schema": {
      "name": "full_name",
      "email": "email"
    },
    "count": 2,
    "format": "json",
    "language": "en_US"
  }'
```

> **Note:** If you hit the rate limit, you will see `HTTP/1.1 429 TOO MANY REQUESTS` in the output, along with the `Retry-After` header.