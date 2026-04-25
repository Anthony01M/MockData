# API Integration Examples
To generate mock data, you send a `POST` request to the `/generate` endpoint with a JSON payload defining your schema. 

The examples below demonstrate how to structure and send this request across various programming languages. Each snippet includes best practices such as setting the correct `Content-Type` header and basic error handling.

## Rate Limiting
The API enforces daily rate limits based on the requested row count and the client's IP address. Successful requests and rate-limited requests will include the following headers:
* `X-RateLimit-Limit`: The maximum number of rows allowed per day.
* `X-RateLimit-Remaining`: The number of rows remaining in the current window.

If a client exceeds their limit, the API returns a `429 Too Many Requests` status code. The response will include a `Retry-After` header indicating how many seconds to wait before trying again. **Your code should catch this status code and implement a backoff strategy.**

> **Note:** Remember to replace `PORT` and `localhost` with the actual address and port where your API server is running on.

## Available Examples
* [cURL](curl.md)
* [Java](java.md)
* [JavaScript](javascript.md)
* [Python](python.md)
* [Rust](rust.md)
* [TypeScript](typescript.md)