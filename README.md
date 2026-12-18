# Laravel Rust Iran Validator

[فارسی](README.fa.md)

Rust-native, offline validation and canonicalization for Iranian personal and
legal entity national IDs, economic codes, mobile and landline numbers, bank
cards, IBANs (Sheba), postal codes, and passport numbers. The default library
has no dependencies. Enable `laravel` for native Laravel Rust request
validation. The crate requires Rust 1.99 or later. See the [verified
compatibility matrix](docs/compatibility.md) for tested toolchains and
platforms.

## Standalone Rust

The crate is unpublished. Add it as a path dependency while developing locally.
Once 0.1.0 is available in your registry, use
`cargo add laravel-rust-iran-validator@0.1.0`.

```toml
[dependencies]
laravel-rust-iran-validator = { path = "../laravel-rust-iran-validator" }
```

```rust
use laravel_rust_iran_validator::{IranMobile, IranNationalId, Locale};

fn main() -> Result<(), laravel_rust_iran_validator::ValidationError> {
    let id = "۰۱۲-۳۴۵۶۷۸-۹".parse::<IranNationalId>()?;
    assert_eq!(id.as_str(), "0123456789");
    assert!(IranNationalId::is_valid("0123456789"));
    assert_eq!(IranMobile::normalize("۰۰۹۸ ۹۱۲ ۰۰۰ ۱۲۳۴")?, "+989120001234");

    let error = IranNationalId::validate("0123456788").unwrap_err();
    assert_eq!(error.message(Locale::Persian), "رقم کنترل با مقدار واردشده سازگار نیست.");
    Ok(())
}
```

Every identifier type supports `is_valid`, `validate`, `normalize`,
`str::parse`, and `TryFrom<&str>`. `validate` and parsing return a distinct
validated type. `normalize` returns the canonical string after the same
checks. `ValidationError` exposes the identifier, reason, and localized
message. Its `Display` is English. Errors omit submitted values and validated
types redact their `Debug` output. `as_str` and `into_string` expose the
canonical text explicitly.

## Accepted input

ASCII, Persian (`۰–۹`), and Arabic-Indic (`٠–٩`) digits can appear in the
same input. Leading zeros in identifiers are preserved. Telephone numbers
are normalized to international form. Surrounding whitespace is trimmed using
Rust's Unicode whitespace definition. Internally a separator is a single
ASCII space or hyphen where the table allows it. Internal tabs, nonbreaking
spaces, directional marks, and unrelated characters are rejected.
Raw input is limited to 256 UTF-8 bytes before trimming, including
surrounding whitespace. The limit is available as `MAX_INPUT_BYTES`.

| Rust type | Validation and canonical output | Internal separators |
|---|---|---|
| `IranNationalId` | Ten digits, modulo-11 check, all-equal placeholders rejected | Space or hyphen at 3–6–1 boundaries |
| `IranMobile` | Ten national digits in the published mobile ranges, canonical `+98…` | Space or hyphen between digits. Accepted prefixes are `0`, `+98`, `0098`, bare `98`, or none |
| `IranCardNumber` | Sixteen digits, Luhn, all-zero placeholder rejected | Space or hyphen at 4–4–4–4 boundaries |
| `IranIban` | Case-insensitive ASCII `IR` followed by 24 digits, MOD 97-10, canonical uppercase | Space at printed four-character boundaries, including before the final two digits |
| `IranPostalCode` | Ten digits | Space or hyphen at the 5–5 boundary |
| `IranLegalEntityId` | Eleven digits and the legal entity modulo-11 checksum, all-equal placeholders rejected | Compact only |
| `IranEconomicCode` | Current taxpayer formats and a historical twelve-digit format | Compact only |
| `IranLandline` | Full fixed numbers in the published ranges, plus documented legacy Tehran numbers, canonical `+98…` | Space or hyphen between digits. Same dialing forms as mobile |
| `IranPassportNumber` | An ASCII letter and eight digits, or legacy `D` and seven digits. The letter is uppercased | Compact only |

Grouping is optional. For formats with multiple boundaries, each allowed
boundary can be omitted independently. Keep identifiers as strings in
request payloads and application code. See the [validation specifications
and references](docs/specifications.md) for algorithm and policy details.

These are structural checks. Successful validation does not establish
identity, ownership, assignment, account status, or postal deliverability.
The card check alone cannot determine the issuer's country. The postal check
covers the ten-digit shape. The mobile and fixed prefix tables reflect the
CRA plan published by the ITU on 2026-10-01. The landline rule expands known
seven-digit Tehran subscriber numbers, including `021 234 0000` to
`+982122340000`. Local-only numbers, short codes, extensions, and other
historical migrations are outside its scope. The passport rule checks the
printed format. Digits without their prefix, full MRZ lines, and unverified
legacy series are outside its scope.

### Economic code categories

The default rule validates eleven digits as a legal entity ID, twelve digits
as an obsolete economic code for archival data, and fourteen digits as a
personal national ID followed by a four-digit case serial starting at
`0001`. The current legal entity and individual formats reuse the
corresponding national ID checksums.

For an eleven-digit civil partnership ID or a foreign national's twelve-digit
identifier with a two-digit case serial starting at `01`, pick the category
explicitly. This also lets a caller require a current format and reject an
archival code. Civil partnership, foreign national and legacy checks cover
format. They cannot establish tax registration or case status. A personal
national ID by itself, the reported older thirteen-digit individual layout,
and invoice or tax-memory identifiers are outside the supported formats.

```rust
use laravel_rust_iran_validator::{EconomicCodeKind, IranEconomicCode};

let code = IranEconomicCode::validate_as("۰۱۲۳۴۵۶۷۸۹۰۰۰۱", EconomicCodeKind::Individual)?;
assert_eq!(code.as_str(), "01234567890001");
```

## Bank and mobile operator lookups

`BankRegistry` looks up six- or eight-digit card prefixes, complete card
numbers, three-digit Iranian IBAN bank codes, and complete Iranian IBANs.
The bundled assignments are six digits. Historical identifiers return their
original institution and its documented successor, if any. Pass a full
number to its validator separately when you also need a checksum check.

`OperatorRegistry` accepts mobile prefixes and complete mobile numbers. It
reports the numbering-plan range and, where documented, its original
operator. A valid range can have an unknown operator. Ported numbers can
have a different current operator.

```rust
use laravel_rust_iran_validator::{
    Locale,
    registry::{BankRegistry, OperatorRegistry},
};

let bank = BankRegistry.by_iban_code("۰۱۷").unwrap();
assert_eq!(bank.name(Locale::Persian), "بانک ملی ایران");
let original = OperatorRegistry.by_number("+98 912 000 1234")
    .and_then(|allocation| allocation.original_operator());
assert_eq!(original.map(|operator| operator.id), Some("mci"));
```

The [reference data guide](docs/reference-data.md) records dataset versions,
sources, licenses, and the update procedure. The registries run offline.

## Validation policies

The original constructors use flexible input, all three numeral systems,
and structural validation. Use `is_valid_with`, `validate_with`, or
`normalize_with` to select a policy for one call. Use `validate_as_with`
when checking an economic code against a specific taxpayer category.

- `InputFormat::Strict` requires compact input, uppercase Latin letters, and
  canonical `+98` telephone input. Allowed Unicode digits still normalize
  to ASCII. Flexible mode accepts the documented grouping, casing, and
  dialing forms.
- `NumeralSystems` accepts `ASCII`, `PERSIAN`, `ARABIC_INDIC`, or any
  combination using `union`. The output stays canonical under every policy.
- `ReferencePolicy::RequireKnown` checks the bank or original operator
  after structural validation. It applies to cards, IBANs, and mobile
  numbers and includes documented historical entries.

## Laravel Rust

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "0.4", default-features = false }
laravel-rust-iran-validator = { path = "../laravel-rust-iran-validator", features = ["laravel"] }
```

```rust
use laravel_rust_iran_validator::integration::{IranMobileRule, IranNationalIdRule};

#[laravel::input]
#[validate(anyone)]
struct RegisterRequest {
    #[validate(required, IranNationalIdRule)]
    national_id: String,

    #[validate(required, IranMobileRule)]
    mobile: String,
}
```

`IranCardNumberRule`, `IranIbanRule`, `IranPostalCodeRule`,
`IranLegalEntityIdRule`, `IranEconomicCodeRule`, `IranLandlineRule`, and
`IranPassportNumberRule` are also available in `integration`. Use
`#[validate(required, IranEconomicCodeRule::for_kind(EconomicCodeKind::CivilPartnership))]`
to select a taxpayer category in a Laravel input. The rules use Laravel's standard missing/blank
handling and preserve the original string. Use `required` for mandatory
fields. Extract `Valid<RegisterRequest>` in a handler, and parse the field
with the matching core type when you need its canonical value. Laravel
returns its usual JSON HTTP 422 response for invalid API requests.

The custom rules default to English. Register the provider in your
application and set `IRAN_VALIDATOR_LOCALE=fa` for Persian. Supported
configuration values are `en`, `fa`, and `fa-IR`, case-insensitively. Laravel
reports unsupported values as startup configuration errors. Built-in rules
such as `required` use the application's Laravel messages.

The provider also installs the separate typed `ValidationPolicy` section and
registers both lookup services. Handlers can receive `Inject<BankRegistry>`
and `Inject<OperatorRegistry>` before their `Valid<T>` body extractor. Configure
the app policy with `config.set(ValidationPolicy { .. })` or these environment
variables.

| Environment variable | Values | Default |
|---|---|---|
| `IRAN_VALIDATOR_INPUT_FORMAT` | `flexible`, `strict` | `flexible` |
| `IRAN_VALIDATOR_NUMERALS` | `all` or a comma-separated selection of `ascii`, `persian`, `arabic-indic` | `all` |
| `IRAN_VALIDATOR_REFERENCE_DATA` | `structural`, `require-known` | `structural` |

Use `IranMobileRule::with_policy(policy)` in a field attribute to replace
the app policy for that field. Use
`IranEconomicCodeRule::for_kind_with_policy(kind, policy)` to specify both
the taxpayer category and the field policy. Laravel trims strings before
validation by default. Use `TrimStrings::except` for fields where strict
validation must see surrounding whitespace. [Laravel trim middleware](https://docs.rs/crate/laravel-rust/0.4.0/source/docs/middleware.md).

```rust
use laravel::Application;
use laravel_rust_iran_validator::{
    Locale,
    integration::{IranValidatorConfig, IranValidatorServiceProvider},
};

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(IranValidatorServiceProvider);
    })
    .with_config(|config, _env| {
        config.set(IranValidatorConfig { locale: Locale::Persian });
    })
    .with_errors(|errors, _| {
        errors.dont_flash(["national_id", "mobile", "card", "iban", "postal_code"]);
    })
    .create();
```

The `dont_flash` setting keeps the listed form fields out of session-backed
old input on browser redirects. Use the actual field paths in the app.
[Laravel old-input configuration](https://laravel.com/rust/docs/main/errors#keeping-input-out-of-old-input).

```sh
cargo run --example core
cargo run --example localized_errors
cargo run --features laravel --example laravel_validation
cargo run --features laravel --example laravel_registry
```

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) ·
[Architecture](docs/architecture.md) · [Benchmarks](docs/performance.md) ·
[Security](SECURITY.md) · [MIT license](LICENSE)
