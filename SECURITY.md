# Security

## Reporting a vulnerability

Use GitHub private vulnerability reporting when available, or contact the
repository maintainers privately. Include the affected commit or version,
features, observed impact, and a minimal reproduction with synthetic data.
Keep real identifiers, credentials, and production request bodies out of
reports.

## Validation boundaries

The validators and lookup services reject raw inputs over 256 UTF-8 bytes
before scanning whitespace or allocating normalization storage. Supported
digits and separators are enumerated. Short, malformed, or oversized input
is rejected with a structured error or an unknown lookup result. Applications
still control request body limits and the parsing and logging of raw payloads.

## Handling identifier data

Core validation errors and the Laravel rule messages omit submitted values.
Validated identifiers redact their `Debug` output. Callers need to protect
the raw request and any canonical string they extract. For Laravel browser
forms, exclude sensitive fields from old input using the application's
`dont_flash` setting. [Laravel error handling](https://laravel.com/rust/docs/main/errors#keeping-input-out-of-old-input).

Treat successful validation as evidence of structural conformance.
Assignment, ownership, identity, and account status require independent
verification.

## Maintenance

Run the local RustSec advisory, license, and source checks when the lockfiles
change. Use [the test and fuzz commands](CONTRIBUTING.md) to investigate
changes with synthetic input. The core has no normal
dependencies when the `laravel` feature is disabled. See the [architecture
notes](docs/architecture.md) and [reference data guide](docs/reference-data.md)
for the scope of the offline checks.
