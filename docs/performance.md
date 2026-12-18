# Performance

The harness uses synthetic fixtures, `std::hint::black_box`, and the Cargo
bench profile. It reports the median of seven timed samples, with one
million operations per sample and up to 10,000 warm-up operations. Run it
with the standalone feature set from a quiet machine.

```sh
cargo bench --locked --no-default-features --bench validators
```

Set `IRAN_BENCH_ITERATIONS` to a positive integer to change the sample
size, or set `IRAN_BENCH_CASE` to a case from the table to isolate it.

## Windows throughput

Timings use Rust 1.100.1, the Windows x64 MSVC target, Windows 11 build
26300, and an Intel Core i5-11260H. Runs were pinned to the same logical
processor and built with the Cargo bench profile. The
fixtures sample successful validation, normalization, or lookup. They do
not cover every policy combination or all malformed input.

Ranges span two per-run medians for version 0.1.0. Throughput is given in
millions of operations per second.

| Case | ns/op | Million ops/s |
|---|---:|---:|
| `national_id` | 74.2–80.5 | 12.42–13.48 |
| `mobile` | 180.7–184.0 | 5.43–5.54 |
| `mobile_domestic` | 186.0–188.1 | 5.32–5.38 |
| `card` | 84.3–90.7 | 11.03–11.86 |
| `iban` | 175.4–180.3 | 5.55–5.70 |
| `normalize_ascii` | 73.2–74.6 | 13.40–13.65 |
| `normalize_mixed` | 76.5–81.1 | 12.34–13.07 |
| `bank_iin` | 49.3–49.5 | 20.19–20.28 |
| `bank_iban_code` | 35.2–37.2 | 26.90–28.45 |
| `operator_number` | 229.4–260.5 | 3.84–4.36 |
| `operator_prefix` | 106.3–117.3 | 8.52–9.41 |

## Linux heap allocations

Valgrind DHAT 3.22.0 measured the release harness in Ubuntu 24.04.5 x64
under WSL2. For each fixture, the counts were calculated from the
difference between separate 1,000- and 10,000-iteration runs. With one
warm-up and seven timed loops at each size, the difference is 72,000
calls. This cancels fixed harness allocations and startup costs. The
table reports the heap blocks and requested bytes per call, rounded to
the nearest integer.

| Case | Example operation | Blocks per call | Bytes per call |
|---|---|---:|---:|
| `national_id` | Boolean personal ID validation | 1 | 10 |
| `mobile` | Boolean E.164 mobile validation | 1 | 14 |
| `mobile_domestic` | Boolean validation with Persian digits and separators | 1 | 14 |
| `card` | Boolean card validation | 1 | 16 |
| `iban` | Boolean IBAN validation | 1 | 26 |
| `normalize_ascii` | Validated normalization of an ASCII postal code | 1 | 10 |
| `normalize_mixed` | Same postal normalization with mixed numeral systems | 1 | 10 |
| `bank_iin` | Bank lookup from an ASCII IIN | 0 | 0 |
| `bank_iban_code` | Bank lookup from an ASCII IBAN bank code | 0 | 0 |
| `operator_number` | Operator lookup from an E.164 number | 1 | 14 |
| `operator_prefix` | Operator lookup from a five-digit prefix | 1 | 14 |

Use the executable printed by Cargo in the `Executable` line and repeat
the DHAT commands with each case name.

```sh
cargo bench --locked --no-default-features --bench validators --no-run
benchmark=/path/to/the/emitted/validators-executable
for iterations in 1000 10000; do
    IRAN_BENCH_CASE=bank_iin IRAN_BENCH_ITERATIONS="$iterations" \
        valgrind --tool=dhat --dhat-out-file="dhat-bank-iin-$iterations.json" "$benchmark"
done
```

Unicode variants of the two bank-code fixtures may allocate a short
buffer to map digits to ASCII. Timing and allocation figures are
fixture-specific. The harness and profiler require no unsafe crate code
or additional runtime dependencies.
