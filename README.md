# MockData
MockData is a small Rust API for generating fake data for testing and development. It uses the [fake](https://crates.io/crates/fake) crate for localized values and can return JSON, CSV, XML, or HTML.

> Note: This project is for me to practice Rust, so the code may not be the best there is out there.
> There was minimal AI assistance in the code (such as the generator part or the language constant functions, I hit tab to speed things up).
> The documentation was written by AI and reviewed by me.
> As I'm still a beginner in rust, I highly do NOT recommend learning from this project, if that is your purpose.

## Quick Use
Send `POST /generate` with a body like this:

```json
{
	"schema": {
		"name": "full_name",
		"email": "email",
		"city": "city",
		"created_at": "datetime"
	},
	"count": 5,
	"format": "json",
	"language": "en_US"
}
```

## What It Supports
- Names, emails, usernames, passwords, domains, IPs, URLs, phones, addresses, companies, finance values, files, colors, dates, random numbers, UUIDs, booleans, and lorem text.
- Output formats: `json`, `csv`, `xml`, `html`.
- Locales: `en`, `fr`, `ar`, `zh_CN`, `zh_TW`, `ja_JP`, `pt_BR`, `pt_PT`, `de_DE`, `it_IT`, `cy_GB`, `nl_NL`, `tr_TR`, `fa_IR`.

See [docs/README.md](docs/README.md) for the docs index and [docs/fields.md](docs/fields.md) for the full field list.

## License
This project is licensed under a non-commercial attribution license. You may use, modify, and share it for non-commercial purposes only if you keep credit to the author and this notice. Commercial use requires permission.

## Contributing
See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution notes.