# Architecture

## Standalone core

Every validator owns a canonical ASCII representation. The shared input
normalizer handles Unicode digits, permitted separators and, where
applicable, ASCII letters and dialing prefixes. Identifier modules own
their length, country, checksum, and numbering checks. Errors carry an
identifier kind and static reason, and localization renders them without
the submitted text. The core has no runtime dependencies.

The raw input bound is checked in constant time before trimming. Normalized
storage is sized to the identifier's ASCII limit. Current phone
normalization reuses its buffer for E.164 output. The small, immutable
operator tables stay prefix-sorted for binary search, with tests for order
and prefix widths. The registry's ASCII IIN and bank-code paths borrow the
supplied prefix.

`ValidationPolicy` controls input layout, allowed digit scripts, and optional
reference checks. The ordinary constructors use `ValidationPolicy::default()`.
`validate_with`, `is_valid_with`, and `normalize_with` take a policy for one
call. Strict layout accepts compact input, requires uppercase letters and
international `+98` telephone input, and skips flexible-only conversions
such as the historical Tehran migration. Script selection is independent
of layout. Canonical output keeps its existing invariants, including
leading zeros in identifiers and E.164 telephone numbers.

## Registry boundaries

`BankRegistry` and `OperatorRegistry` are stateless services over immutable
versioned Rust data. Lookup performs shape checks and can inspect a bank
code even when the full identifier fails its checksum. Bank lookups preserve
the original historical institution and provide its documented successor
separately. The mobile lookup returns a numbering-plan prefix and, when
documented, the original operator assignment. The plan table is shared
with mobile validation. [Reference sources and update workflow](reference-data.md).

Structural validation always runs first. With `ReferencePolicy::RequireKnown`,
card and IBAN validators then require a bank association and the mobile
validator requires a documented original operator assignment. Other
identifiers have no additional registry check. Historical associations
qualify as known. This policy checks the bundled snapshot and cannot
confirm current account status, issuer availability or a ported operator.

## Optional Laravel Rust adapter

The `laravel` feature implements Laravel Rust 0.4's `ValidationRule` trait.
The existing `IranValidatorConfig` owns the message locale.
`IranValidatorServiceProvider` adds a separate `ValidationPolicy` config
section and registers `BankRegistry` and `OperatorRegistry` with
`Registrar::instance`. Handlers take `Inject<BankRegistry>` and
`Inject<OperatorRegistry>` before a body extractor such as `Valid<T>`. The
services retain no request data.

The normal unit rules use the application's typed policy, with default
behavior outside a configured app. `with_policy` replaces that policy for
one field. Economic code rules can also require a taxpayer category.
Validation operates on the string delivered by Laravel. The framework's
default `TrimStrings` middleware runs first; configure
`TrimStrings::except` for fields where strict validation must see leading
or trailing whitespace. JSON validation failures use native Laravel 422
responses, and localized rule messages contain no submitted values.
[Laravel Rust 0.4 crate source and guides](https://docs.rs/crate/laravel-rust/0.4.0/source/docs/).
