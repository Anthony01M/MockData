# Java
## java.net.http.HttpClient (Java 11+)
Using the built-in `HttpClient` to send a JSON `POST /generate` request. This example includes error handling and reads the response body as a String.

```java
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;

public class Main {
    public static void main(String[] args) {
        String jsonPayload = """
            {
              "schema": {
                "name": "full_name",
                "email": "email"
              },
              "count": 2,
              "format": "json",
              "language": "en_US"
            }
            """;

        HttpClient client = HttpClient.newHttpClient();
        HttpRequest request = HttpRequest.newBuilder()
                .uri(URI.create("http://localhost:PORT/generate"))
                .header("Content-Type", "application/json")
                .POST(HttpRequest.BodyPublishers.ofString(jsonPayload))
                .build();

        try {
            HttpResponse<String> response = client.send(request, HttpResponse.BodyHandlers.ofString());
            
            if (response.statusCode() == 429) {
                String retryAfter = response.headers().firstValue("Retry-After").orElse("unknown");
                throw new RuntimeException("Rate limit exceeded. Try again in " + retryAfter + " seconds.");
            }
            
            if (response.statusCode() >= 200 && response.statusCode() < 300) {
                String remaining = response.headers().firstValue("X-RateLimit-Remaining").orElse("unknown");
                System.out.println("Quota remaining: " + remaining + " rows");
                System.out.println("Generated Data: " + response.body());
            } else {
                throw new RuntimeException("HTTP error! Status: " + response.statusCode());
            }
        } catch (Exception e) {
            System.err.println("Error generating data: " + e.getMessage());
        }
    }
}
```