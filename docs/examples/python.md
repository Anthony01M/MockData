# Python
## Requests Library
Using the popular `requests` library. This example includes `try/except` error handling and checks for successful HTTP status codes.

```python
import requests
import time

try:
  response = requests.post(
    'http://localhost:PORT/generate',
    json={
      'schema': {'name': 'full_name', 'email': 'email'}, 
      'count': 2, 
      'format': 'json', 
      'language': 'en_US'
    }
  )
  
  # Handle Rate Limiting explicitly
  if response.status_code == 429:
    retry_after = response.headers.get('Retry-After', 'unknown')
    raise Exception(f"Rate limit exceeded. Try again in {retry_after} seconds.")
    
  # Raise an exception for other bad status codes (4xx or 5xx)
  response.raise_for_status()
  
  data = response.json()
  remaining = response.headers.get('X-RateLimit-Remaining')
  
  print(f'Quota remaining: {remaining} rows')
  print('Generated Data:', data)

except Exception as error:
  print(f'Error generating data: {error}')
```