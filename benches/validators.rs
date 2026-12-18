#![forbid(unsafe_code)]

use laravel_rust_iran_validator::{
    IranCardNumber, IranIban, IranMobile, IranNationalId, IranPostalCode,
    registry::{BankRegistry, OperatorRegistry},
};
use std::{env, hint::black_box, time::Instant};

const SAMPLES: usize = 7;
const DEFAULT_ITERATIONS: u64 = 1_000_000;

struct Benchmarks {
    iterations: u64,
    selected: Option<String>,
    ran: bool,
}

impl Benchmarks {
    fn measure<T>(&mut self, label: &str, operation: impl Fn() -> T) {
        if self.selected.as_deref().is_some_and(|case| case != label) {
            return;
        }
        self.ran = true;
        for _ in 0..self.iterations.min(10_000) {
            black_box(operation());
        }

        let mut elapsed = [0.0; SAMPLES];
        for sample in &mut elapsed {
            let start = Instant::now();
            for _ in 0..self.iterations {
                black_box(operation());
            }
            *sample = start.elapsed().as_secs_f64();
        }
        elapsed.sort_by(f64::total_cmp);
        let median = elapsed[SAMPLES / 2];
        let iterations = self.iterations as f64;
        println!(
            "{label:24} {:>10.1} ns/op {:>13.0} ops/s",
            median * 1.0e9 / iterations,
            iterations / median,
        );
    }
}

fn main() {
    let iterations = match env::var("IRAN_BENCH_ITERATIONS") {
        Ok(value) => value
            .parse::<u64>()
            .ok()
            .filter(|value| *value > 0)
            .expect("IRAN_BENCH_ITERATIONS must be a positive integer"),
        Err(_) => DEFAULT_ITERATIONS,
    };
    let mut benchmarks = Benchmarks {
        iterations,
        selected: env::var("IRAN_BENCH_CASE").ok(),
        ran: false,
    };
    println!("{SAMPLES} samples × {iterations} operations, median of samples");

    benchmarks.measure("national_id", || {
        IranNationalId::is_valid(black_box("0123456789"))
    });
    benchmarks.measure("mobile", || {
        IranMobile::is_valid(black_box("+989120001234"))
    });
    benchmarks.measure("mobile_domestic", || {
        IranMobile::is_valid(black_box("۰۹۱۲-۰۰۰-۱۲۳۴"))
    });
    benchmarks.measure("card", || {
        IranCardNumber::is_valid(black_box("6037990000000006"))
    });
    benchmarks.measure("iban", || {
        IranIban::is_valid(black_box("IR060170000000000000000000"))
    });
    benchmarks.measure("normalize_ascii", || {
        IranPostalCode::normalize(black_box("0123456789"))
    });
    benchmarks.measure("normalize_mixed", || {
        IranPostalCode::normalize(black_box("۰١2۳٤5۶7٨9"))
    });
    benchmarks.measure("bank_iin", || BankRegistry.by_iin(black_box("603799")));
    benchmarks.measure("bank_iban_code", || {
        BankRegistry.by_iban_code(black_box("017"))
    });
    benchmarks.measure("operator_number", || {
        OperatorRegistry.by_number(black_box("+989120001234"))
    });
    benchmarks.measure("operator_prefix", || {
        OperatorRegistry.by_prefix(black_box("09981"))
    });
    assert!(
        benchmarks.ran,
        "IRAN_BENCH_CASE must name a listed benchmark"
    );
}
