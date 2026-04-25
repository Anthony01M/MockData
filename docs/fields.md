# Supported Fields
These are the `schema` values accepted by `POST /generate`.

## Names

- `name`, `first_name`
- `last_name`
- `prefix`
- `suffix`
- `title`
- `full_name`, `fullname`, `full name`

## Internet

- `email`, `free_email`
- `safe_email`
- `username`
- `password`
- `domain`
- `domain_suffix`
- `ipv4`
- `ipv6`
- `mac`
- `url`
- `user_agent`
- `free_email_provider`

## Addresses

- `city`
- `street_name`
- `street_address`
- `secondary_address`
- `building_number`
- `zip`, `postcode`, `zipcode`
- `state`, `province`
- `state_abbr`
- `country`
- `country_code`
- `latitude`
- `longitude`
- `city_prefix`
- `city_suffix`
- `street_suffix`
- `geohash`
- `zip_code`
- `secondary_address_type`

## Companies

- `company_name`
- `company_suffix`
- `company buzzword`, `buzzword`
- `company catch_phrase`, `catch_phrase`
- `company bs`
- `company profession`, `profession`
- `company industry`, `industry`

## Finance

- `credit_card`
- `currency_code`
- `currency_name`
- `currency_symbol`
- `bic`
- `isin`
- `isbn`, `isbn10`, `isbn13`

## Phones

- `phone`, `phone_number`
- `cell_number`

## Lorem

- `word`
- `words`
- `sentence`
- `sentences`
- `paragraph`
- `paragraphs`

## Dates and Time

- `date`
- `time`
- `time_12h`
- `datetime`
- `iso_time`, `time_rfc3339`
- `iso_datetime`, `datetime_rfc3339`
- `unix_time`
- `year`
- `month`
- `day`

## System and Misc

- `uuid`
- `boolean`, `bool`
- `file_name`
- `file_extension`
- `file_path`
- `dir_path`
- `mime_type`
- `semver`
- `semver_stable`
- `semver_unstable`
- `hex_color`
- `rgb_color`
- `rgba_color`
- `hsl_color`
- `hsla_color`
- `color`
- `time_zone`

## Dynamic Values
These forms take parameters after a colon.

- `password:min,max,options` (e.g. `password:8,16,lowercase,uppercase,numbers,symbols`)
- `words:count`
- `sentence:min,max`
- `sentences:count`
- `paragraph:min,max`
- `paragraphs:count`
- `date:format`
- `time:format`
- `time_12h:format`
- `datetime:format`
- `random_int:min,max`
- `random_float:min,max`
- `pick:option1,option2,option3`
- `lorem_words:count`