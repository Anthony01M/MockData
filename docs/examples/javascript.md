# JavaScript
## 1. Native Fetch API
Using the built-in `fetch` API. This example includes `try/catch` error handling and parses the JSON response.

```javascript
try {
  const response = await fetch('http://localhost:PORT/generate', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      schema: { name: 'full_name', email: 'email' },
      count: 2,
      format: 'json',
      language: 'en_US'
    })
  });

  // Handle Rate Limiting (429 Too Many Requests)
  if (response.status === 429) {
    const retryAfter = response.headers.get('Retry-After');
    throw new Error(`Rate limit exceeded. Try again in ${retryAfter} seconds.`);
  }

  // Check for other HTTP errors
  if (!response.ok) {
    throw new Error(`HTTP error! Status: ${response.status}`);
  }

  const data = await response.json();
  
  // Log remaining quota
  const remaining = response.headers.get('X-RateLimit-Remaining');
  console.log(`Quota remaining: ${remaining} rows`);
  
  console.log('Generated Data:', data);

} catch (error) {
  console.error('Error generating data:', error.message);
}
```

## 2. Axios (ES Modules)
Using the `axios` library with `import` syntax. Axios automatically parses JSON responses and throws errors for bad HTTP statuses.

```javascript
import axios from 'axios';

try {
  const response = await axios.post('http://localhost:PORT/generate', {
    schema: { name: 'full_name', email: 'email' },
    count: 2,
    format: 'json',
    language: 'en_US'
  });

  console.log(`Quota remaining: ${response.headers['x-ratelimit-remaining']} rows`);
  console.log('Generated Data:', response.data);
  
} catch (error) {
  if (error.response?.status === 429) {
    const retryAfter = error.response.headers['retry-after'];
    console.error(`Rate limit exceeded. Try again in ${retryAfter} seconds.`);
  } else {
    console.error('Error generating data:', error.response?.data || error.message);
  }
}
```

## 3. Axios (CommonJS)
Using the `axios` library with `require` syntax, standard for older Node.js applications.

```javascript
const axios = require('axios');

axios.post('http://localhost:PORT/generate', {
  schema: { name: 'full_name', email: 'email' },
  count: 2,
  format: 'json',
  language: 'en_US'
})
  .then((response) => {
    console.log(`Quota remaining: ${response.headers['x-ratelimit-remaining']} rows`);
    console.log('Generated Data:', response.data);
  })
  .catch((error) => {
    if (error.response?.status === 429) {
      const retryAfter = error.response.headers['retry-after'];
      console.error(`Rate limit exceeded. Try again in ${retryAfter} seconds.`);
    } else {
      console.error('Error generating data:', error.response?.data || error.message);
    }
  });
```