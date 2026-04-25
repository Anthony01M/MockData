# Output Formats
You can control how the generated data is structured by passing the `format` parameter in your JSON payload. The API will automatically set the appropriate `Content-Type` response header based on the format you select.

If you do not specify a format, the API defaults to `json`.

## Supported Formats
### 1. JSON (`"json"`)
Returns standard, pretty-printed JSON.
* **Content-Type:** `application/json`

**Example Output:**
```json
[
  {
    "name": "full_name",
    "email": "email"
  },
  {
    "name": "full_name",
    "email": "email"
  }
]
```

### 2. CSV (`"csv"`)
Returns Comma-Separated Values. The first row automatically contains the column headers derived from the keys of your schema.
* **Content-Type:** `text/csv`

**Example Output:**
```csv
name,email
full_name,email
full_name,email
```

### 3. XML (`"xml"`)
Returns a custom XML document structure. Values containing special XML characters (like `<`, `>`, or `&`) are automatically escaped.
* **Content-Type:** `application/xml`

**Example Output:**
```xml
<?xml version="1.0" encoding="UTF-8"?>
<records>
  <record>
    <name>full_name</name>
    <email>email</email>
  </record>
  <record>
    <name>full_name</name>
    <email>email</email>
  </record>
</records>
```

### 4. HTML (`"html"`)
Returns a standalone, styled HTML `<table>` element. This is useful for directly rendering data in a browser or embedding in a frontend without needing to write parsing logic. 
* **Content-Type:** `text/html`

**Example Output:**
```html
<table border='1' style='border-collapse: collapse; font-family: sans-serif;'>
  <thead>
    <tr style='background-color: #f2f2f2;'>
      <th style='padding: 8px; text-align: left;'>name</th>
      <th style='padding: 8px; text-align: left;'>email</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td style='padding: 8px;'>full_name</td>
      <td style='padding: 8px;'>email</td>
    </tr>
    <tr>
      <td style='padding: 8px;'>full_name</td>
      <td style='padding: 8px;'>email</td>
    </tr>
  </tbody>
</table>
```

## Errors
If you pass an unsupported format string (e.g., `"yaml"` or `"txt"`), the API will reject the request and return a `400 Bad Request` error specifying the supported formats: `json`, `csv`, `xml`, and `html`.