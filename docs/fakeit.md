# fakeit

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension that generates fake data for tests, a port of the
DuckDB community extension [fakeit](https://github.com/tobilg/duckdb-fakeit) by tobilg. It has all 120 of its
scalar functions, with the same names, arguments and types, so queries carry over:

```sql
SELECT fakeit_name_full() AS name,
  fakeit_contact_email() AS email,
  fakeit_address_city() AS city
FROM generate_series(1, 100);
```

The values come from the Rust crate [fakeit](https://github.com/PumpkinSeed/fakeit) 1.4, as in DuckDB, which calls the
same functions of it with the same settings, e.g. a password length of 16 and sentences of 10 words. Every call of a function
gives a new value.

## Functions

All but two take no arguments. They return a value for every row, never NULL.

#### Address

| Function | Type | |
| --- | --- | --- |
| `fakeit_address_street()` | Varchar | A street address of a number, a prefix, a name and a suffix, e.g. 2112 North Pine ville. |
| `fakeit_address_street_number()` | Varchar | The number of a street address, of three to five digits. |
| `fakeit_address_street_prefix()` | Varchar | A prefix of a street, e.g. North or Lake. |
| `fakeit_address_street_name()` | Varchar | The name of a street, e.g. Pine or Creek. |
| `fakeit_address_street_suffix()` | Varchar | A suffix of a street in lowercase, e.g. ville or town. |
| `fakeit_address_city()` | Varchar | A city. |
| `fakeit_address_state()` | Varchar | A state of the United States, e.g. Ohio. |
| `fakeit_address_state_abr()` | Varchar | The abbreviation of a state of the United States, e.g. OH. |
| `fakeit_address_zip()` | Varchar | A postal code of five digits. |
| `fakeit_address_country()` | Varchar | A country. |
| `fakeit_address_country_abr()` | Varchar | The code of a country, e.g. DE. |
| `fakeit_address_latitude()` | Double | A latitude in degrees, from about -77 to 77: fakeit divides by 1.16. |
| `fakeit_address_longitude()` | Double | A longitude in degrees, from about -155 to 155: fakeit divides by 1.16. |
| `fakeit_address_latitude_in_range(min, max)` | Double | A latitude between min and max degrees, see Arguments. |
| `fakeit_address_longitude_in_range(min, max)` | Double | A longitude between min and max degrees, see Arguments. |

#### Name

| Function | Type | |
| --- | --- | --- |
| `fakeit_name_first()` | Varchar | A first name. |
| `fakeit_name_last()` | Varchar | A last name. |
| `fakeit_name_full()` | Varchar | A first and a last name. |
| `fakeit_name_prefix()` | Varchar | A prefix of a name, e.g. Mr. or Dr. |
| `fakeit_name_suffix()` | Varchar | A suffix of a name, e.g. Jr. or III. |

#### Contact

| Function | Type | |
| --- | --- | --- |
| `fakeit_contact_email()` | Varchar | An email address in lowercase. |
| `fakeit_contact_phone()` | Varchar | A phone number of ten digits. |
| `fakeit_contact_phone_formatted()` | Varchar | A phone number with separators, e.g. (555)123-4567. |

#### Company

| Function | Type | |
| --- | --- | --- |
| `fakeit_company_company()` | Varchar | The name of a company. |
| `fakeit_company_company_suffix()` | Varchar | A suffix of a company, e.g. Inc or LLC. |
| `fakeit_company_buzzword()` | Varchar | A buzzword of business. |
| `fakeit_company_bs()` | Varchar | A phrase of business. |

#### Internet

| Function | Type | |
| --- | --- | --- |
| `fakeit_internet_ipv4_address()` | Varchar | An IPv4 address, each part from 2 to 253. |
| `fakeit_internet_ipv6_address()` | Varchar | An IPv6 address in 2001:cafe::/32. |
| `fakeit_internet_domain_name()` | Varchar | A domain name. |
| `fakeit_internet_domain_suffix()` | Varchar | A top-level domain, e.g. com, without the dot. |
| `fakeit_internet_username()` | Varchar | A user name: a last name and four digits. |
| `fakeit_internet_mac_address()` | Varchar | A MAC address in uppercase hexadecimal. |
| `fakeit_internet_http_method()` | Varchar | An HTTP method, e.g. GET. |

#### UUID

| Function | Type | |
| --- | --- | --- |
| `fakeit_uuid_v1()` | Varchar | A UUID of version 1, from the clock and a fixed node. |
| `fakeit_uuid_v4()` | Varchar | A random UUID of version 4. |

#### Animal

| Function | Type | |
| --- | --- | --- |
| `fakeit_animal_pet_name()` | Varchar | The name of a pet. |
| `fakeit_animal_animal()` | Varchar | An animal. |
| `fakeit_animal_farm()` | Varchar | A farm animal. |
| `fakeit_animal_cat()` | Varchar | A breed of cats. |
| `fakeit_animal_dog()` | Varchar | A breed of dogs. |

#### Beer

| Function | Type | |
| --- | --- | --- |
| `fakeit_beer_name()` | Varchar | The name of a beer. |
| `fakeit_beer_style()` | Varchar | A style of beer. |
| `fakeit_beer_hop()` | Varchar | A variety of hops. |
| `fakeit_beer_yeast()` | Varchar | A yeast of beer. |
| `fakeit_beer_malt()` | Varchar | A malt. |
| `fakeit_beer_ibu()` | Varchar | The bitterness of a beer, from 10 to 99, e.g. 42 IBU. |
| `fakeit_beer_alcohol()` | Varchar | An alcohol content in percent, from about 1.7 to 7.7: fakeit divides 2 to 9 by 1.16, e.g. 3.4348493 %. |
| `fakeit_beer_blg()` | Varchar | A gravity in degrees Balling, from about 4.3 to 16.3: fakeit divides 5 to 19 by 1.16, e.g. 12.021973°Blg. |

#### Color

| Function | Type | |
| --- | --- | --- |
| `fakeit_color_full()` | Varchar | The name of a color. |
| `fakeit_color_hex()` | Varchar | A color as # and six digits: fakeit draws no letters a to f. |
| `fakeit_color_safe()` | Varchar | The name of a web-safe color. |
| `fakeit_color_rgb()` | Varchar | A color as text [R, G, B], each from 0 to 254. |

#### Currency

| Function | Type | |
| --- | --- | --- |
| `fakeit_currency_short()` | Varchar | The code of a currency, e.g. USD. |
| `fakeit_currency_long()` | Varchar | The name of a currency, e.g. United States Dollar. |
| `fakeit_currency_price()` | Varchar | A price as text with two decimals, as fakeit generates it for 0 to 1000. |

#### Date and time

| Function | Type | |
| --- | --- | --- |
| `fakeit_datetime_month()` | Varchar | A month as text, from 1 to 11. |
| `fakeit_datetime_day()` | Varchar | A day of the month as text, from 1 to 27. |
| `fakeit_datetime_week_day()` | Varchar | A day of the week as text, from 0 to 5. |
| `fakeit_datetime_year()` | Varchar | A year as text, from 1980 to about the last year. |
| `fakeit_datetime_hour()` | Varchar | An hour as text, from 0 to 22. |
| `fakeit_datetime_minute()` | Varchar | A minute as text, from 0 to 58. |
| `fakeit_datetime_second()` | Varchar | A second as text, from 0 to 58. |
| `fakeit_datetime_nanosecond()` | Varchar | A nanosecond as text, from 0 to 999999998. |
| `fakeit_datetime_timezone()` | Varchar | The name of a time zone, e.g. Pacific Standard Time. |
| `fakeit_datetime_timezone_full()` | Varchar | The long name of a time zone, with its offset and cities. |
| `fakeit_datetime_timezone_abv()` | Varchar | The abbreviation of a time zone, e.g. PST. |
| `fakeit_datetime_timezone_offset()` | Varchar | The offset of a time zone from UTC in hours, as text, e.g. -8. |
| `fakeit_datetime_date()` | Varchar | A time from 1970 to 2023 as fakeit writes it: DateTime { secs: <seconds since 1970>, nsecs: <nanoseconds> }. |

#### File

| Function | Type | |
| --- | --- | --- |
| `fakeit_file_extension()` | Varchar | A file extension, without the dot. |
| `fakeit_file_mime_type()` | Varchar | A MIME type, e.g. text/plain. |

#### Hacker

| Function | Type | |
| --- | --- | --- |
| `fakeit_hacker_phrase()` | Varchar | A phrase of hacker jargon. |
| `fakeit_hacker_abbreviation()` | Varchar | An abbreviation of hacker jargon, e.g. TCP. |
| `fakeit_hacker_adjective()` | Varchar | An adjective of hacker jargon. |
| `fakeit_hacker_noun()` | Varchar | A noun of hacker jargon. |
| `fakeit_hacker_verb()` | Varchar | A verb of hacker jargon. |
| `fakeit_hacker_ingverb()` | Varchar | A verb of hacker jargon in the -ing form. |

#### Hipster

| Function | Type | |
| --- | --- | --- |
| `fakeit_hipster_word()` | Varchar | A hipster word. |
| `fakeit_hipster_sentence()` | Varchar | A sentence of five words. |
| `fakeit_hipster_paragraph()` | Varchar | Three paragraphs of five sentences of ten words, joined with spaces. |

#### Image

| Function | Type | |
| --- | --- | --- |
| `fakeit_image_url()` | Varchar | The URL of a placeholder image of 640 by 480 pixels on picsum.photos, always the same. |

#### Job

| Function | Type | |
| --- | --- | --- |
| `fakeit_job_title()` | Varchar | A job title. |
| `fakeit_job_descriptor()` | Varchar | A descriptor of a job, e.g. Senior. |
| `fakeit_job_level()` | Varchar | A level of a job. |

#### Language

| Function | Type | |
| --- | --- | --- |
| `fakeit_language_random()` | Varchar | A language. |
| `fakeit_language_abbreviation()` | Varchar | The code of a language, e.g. en. |
| `fakeit_language_programming()` | Varchar | A programming language. |

#### Log level

| Function | Type | |
| --- | --- | --- |
| `fakeit_log_level_general()` | Varchar | A log level, e.g. error. |
| `fakeit_log_level_syslog()` | Varchar | A severity of syslog. |
| `fakeit_log_level_apache()` | Varchar | A log level of Apache. |

#### Password

| Function | Type | |
| --- | --- | --- |
| `fakeit_password_generate()` | Varchar | A password of 17 characters: letters in both cases, digits and special characters. |

#### Payment

| Function | Type | |
| --- | --- | --- |
| `fakeit_payment_credit_card_type()` | Varchar | A type of credit card, e.g. Visa. |
| `fakeit_payment_credit_card_number()` | Varchar | A credit card number with the prefix of a card type, for tests. |
| `fakeit_payment_credit_card_exp()` | Varchar | An expiration date MM/YY, in one of the next nine years. |
| `fakeit_payment_credit_card_cvv()` | Varchar | A card verification code of three digits. |
| `fakeit_payment_credit_card_luhn_number()` | Varchar | 15 digits and a check digit after Luhn, which fakeit writes as 10 instead of 0. |

#### Person

| Function | Type | |
| --- | --- | --- |
| `fakeit_person_ssn()` | Varchar | A social security number of nine digits. |
| `fakeit_person_gender()` | Varchar | male or female. |

#### Status code

| Function | Type | |
| --- | --- | --- |
| `fakeit_status_code_simple()` | BigInt | A common HTTP status code. |
| `fakeit_status_code_general()` | BigInt | An HTTP status code. |

#### User agent

| Function | Type | |
| --- | --- | --- |
| `fakeit_user_agent_chrome()` | Varchar | A user agent of Chrome. |
| `fakeit_user_agent_firefox()` | Varchar | A user agent of Firefox. |
| `fakeit_user_agent_safari()` | Varchar | A user agent of Safari. |
| `fakeit_user_agent_opera()` | Varchar | A user agent of Opera. |
| `fakeit_user_agent_random_platform()` | Varchar | The platform token of Linux or macOS, as fakeit draws it: never Windows, and the same platform for long runs of rows. |
| `fakeit_user_agent_linux_platform_token()` | Varchar | The platform token of Linux in a user agent, e.g. X11; Linux x86_64. |
| `fakeit_user_agent_mac_platform_token()` | Varchar | The platform token of macOS in a user agent, e.g. Macintosh; Intel Mac OS X 10_7_3. |
| `fakeit_user_agent_windows_platform_token()` | Varchar | The platform token of Windows in a user agent, e.g. Windows NT 6.1. |

#### Vehicle

| Function | Type | |
| --- | --- | --- |
| `fakeit_vehicle_vehicle_type()` | Varchar | A type of vehicle. |
| `fakeit_vehicle_car_maker()` | Varchar | A maker of cars. |
| `fakeit_vehicle_car_model()` | Varchar | A model of car. |
| `fakeit_vehicle_fuel()` | Varchar | A fuel of vehicles. |
| `fakeit_vehicle_transmission_gear()` | Varchar | A transmission of vehicles, e.g. Manual. |

#### Words

| Function | Type | |
| --- | --- | --- |
| `fakeit_words_word()` | Varchar | A word of lorem ipsum. |
| `fakeit_words_sentence()` | Varchar | A sentence of ten words of lorem ipsum. |
| `fakeit_words_paragraph()` | Varchar | Three paragraphs of five sentences of ten words, joined with spaces. |
| `fakeit_words_question()` | Varchar | A question of 3 to 9 words. |
| `fakeit_words_quote()` | Varchar | A quote of 3 to 9 words in double quotes, then - and a name. |

#### Generator

| Function | Type | |
| --- | --- | --- |
| `fakeit_generator_generate()` | Varchar | A space: DuckDB's extension gives fakeit the template `{firstname} {lastname}`, whose tags fakeit does not know and leaves out. |

#### Boolean

| Function | Type | |
| --- | --- | --- |
| `fakeit_bool()` | Bool | true or false, from a generator of rand: that of fakeit always gives false. |

## Arguments

`fakeit_address_latitude_in_range(min, max)` and `fakeit_address_longitude_in_range(min, max)` take two Doubles,
constants or columns. The host binds the call to them, as SQL does: integers are Doubles, and text is an error.

| Argument | |
| --- | --- |
| `min` | The smallest coordinate in degrees |
| `max` | The largest coordinate in degrees |

The value is NULL if a bound is NULL. fakeit takes bounds from -90 to 90 for latitudes and from -180 to 180 for
longitudes, with `min <= max`, and ignores others: then the value is any latitude, also for a longitude, as in DuckDB.
Bounds that it takes but that are less than 1 degree apart are an error: fakeit panics for them.

fakeit draws a whole number of degrees from `max - min` and divides it by 1.16 after it adds `min`, so values are
inside the bounds only if the bounds are around 0. DuckDB's extension has the same values.

## Types

| SQL | Functions |
| --- | --- |
| Varchar | All but those below. Also numbers, as in DuckDB, e.g. `fakeit_datetime_year()` and `fakeit_currency_price()` |
| Double | `fakeit_address_latitude()`, `fakeit_address_longitude()` and the two with bounds |
| BigInt | `fakeit_status_code_simple()`, `fakeit_status_code_general()` |
| Bool | `fakeit_bool()` |

## Random state

fakeit draws from one generator of the module, that of [simplerand](https://github.com/PumpkinSeed/simplerand), which
seeds itself from the clock. In WebAssembly every instance has its own, and instances that start in the same tick of
the clock would generate the same rows. So every evaluator, a worker of the scalar function, has a state of its own: a
generator of [rand](https://github.com/rust-random/rand), seeded from the entropy of the host (WASI's random, in
browsers `crypto.getRandomValues`), which gives the seed of simplerand. Before a batch the evaluator puts its seed into
simplerand, and takes it back after the batch, so evaluators on one instance do not share it. `fakeit_bool()` draws from
the rand generator of the evaluator.

`fakeit_uuid_v4()` takes 16 bytes of the entropy of the host for every value. `fakeit_uuid_v1()` takes the clock and the
fixed node of fakeit: values of the same tick are the same, and browsers have coarse clocks.

The values cannot be repeated: DuckDB's extension has no seed, and neither has this one.

## Differences from DuckDB

- **Volatility.** DuckDB's extension declares its functions volatile, so DuckDB calls them for every row. A manifest
  cannot say so: the host decides. A host that evaluates a call without arguments once per query would give every row
  the same value.
- **Bounds less than 1 degree apart** are an error instead of a panic of fakeit.
- **No documentation in the catalog.** DuckDB's extension gives every function an example and the categories `fakeit`
  and the part of the name after it, e.g. `address`. The manifest has a description for every function and examples
  for the extension.

## Build and test

```
bazel build -c opt //:fakeit   # bazel-bin/fakeit.wasm
bazel test //...
```

- `unit_test` tests the random state of evaluators, formats and the bounds.
- `values_test` runs the compiled extension with `dbdcx-driver`: every function of the manifest for batches without
  columns, and checks the row counts, the types, the formats of fakeit, that evaluators have different values, the
  bounds as constants, columns and NULL, and that bounds of text are rejected.
- `browser_test_chromium`, `browser_test_firefox` and `browser_test_webkit` run functions with and without arguments
  in browsers, on rows of arguments, and check what their values look like, the bounds of every row and NULL.
- `hyper_test_chromium` runs SQL on the extension in Hyper ([tests/hyper.mjs](../tests/hyper.mjs)), with the hyperdb-wasm
  of the SDK.

`bazel run @dbdcx//bazel:rustfmt` formats the code.

Keep the SDK commit in `MODULE.bazel`, `.github/workflows/build.yml` and `.github/workflows/release.yml` in sync.
To build against a local checkout, add this to `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

## License

DuckDB's extension has no license file. This port copies no code of it, only the names, arguments and types of its
functions and the settings with which it calls fakeit. fakeit is under the MIT license, copyright 2020 Ferenc Fabian
(PumpkinSeed), and so is simplerand by the same author, by its crate metadata. The extension uses them as crates,
unchanged.
