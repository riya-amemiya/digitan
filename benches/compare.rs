use std::hint::black_box;
use std::time::{Duration, Instant};

const ROUNDS: usize = 9;
const SAMPLE: Duration = Duration::from_millis(5);

trait Answer {
    fn text(&self) -> String;
}

impl Answer for digitan::BigUint {
    fn text(&self) -> String {
        self.to_string()
    }
}

impl Answer for digitan::BigInt {
    fn text(&self) -> String {
        self.to_string()
    }
}

impl Answer for num_bigint::BigUint {
    fn text(&self) -> String {
        self.to_string()
    }
}

impl Answer for num_bigint::BigInt {
    fn text(&self) -> String {
        self.to_string()
    }
}

impl Answer for String {
    fn text(&self) -> String {
        self.clone()
    }
}

impl Answer for Vec<u8> {
    fn text(&self) -> String {
        format!("{self:?}")
    }
}

fn operand(bytes: usize, seed: u64) -> Vec<u8> {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut out: Vec<u8> = (0..bytes)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        })
        .collect();
    out[0] |= 0x80;
    out[bytes - 1] |= 1;
    out
}

fn sample<T>(run: &impl Fn() -> T, count: u32) -> Duration {
    let start = Instant::now();
    for _ in 0..count {
        black_box(run());
    }
    start.elapsed()
}

fn repeats<T>(run: &impl Fn() -> T) -> u32 {
    let mut count = 1;
    while sample(run, count) < SAMPLE && count < 1 << 24 {
        count *= 2;
    }
    count
}

fn time(nanos: f64) -> String {
    if nanos < 1e3 {
        format!("{nanos:.1} ns")
    } else if nanos < 1e6 {
        format!("{:.2} us", nanos / 1e3)
    } else {
        format!("{:.3} ms", nanos / 1e6)
    }
}

fn row<A: Answer, B: Answer>(name: &str, ours: impl Fn() -> A, theirs: impl Fn() -> B) {
    assert_eq!(ours().text(), theirs().text(), "{name}");
    let (count, other) = (repeats(&ours), repeats(&theirs));
    let mut best = [f64::MAX; 2];
    for round in 0..ROUNDS {
        for side in [round % 2, 1 - round % 2] {
            let nanos = if side == 0 {
                sample(&ours, count).as_nanos() as f64 / f64::from(count)
            } else {
                sample(&theirs, other).as_nanos() as f64 / f64::from(other)
            };
            best[side] = best[side].min(nanos);
        }
    }
    let [ours, theirs] = best;
    println!(
        "| {name} | {} | {} | {:.2} |",
        time(ours),
        time(theirs),
        theirs / ours
    );
}

macro_rules! compare {
    ($name:expr, $library:ident, $run:expr) => {{
        let ours = {
            use digitan as $library;
            $run
        };
        let theirs = {
            use num_bigint as $library;
            $run
        };
        row(&$name, ours, theirs);
    }};
}

fn powers() {
    for (bits, exponent, modulus) in [
        (256, operand(32, 1), operand(32, 2)),
        (2048, vec![1, 0, 1], operand(256, 3)),
        (2048, operand(256, 4), operand(256, 5)),
        (4096, vec![1, 0, 1], operand(512, 6)),
        (2048, operand(256, 7), {
            let mut even = operand(256, 8);
            even[255] ^= 1;
            even
        }),
    ] {
        let base = operand(bits / 8, 9);
        let parity = if modulus[modulus.len() - 1] & 1 == 1 {
            "odd"
        } else {
            "even"
        };
        let size = exponent.len() * 8;
        compare!(
            format!("modpow, {bits}-bit {parity} modulus, {size}-bit exponent"),
            library,
            {
                let base = library::BigUint::from_bytes_be(&base);
                let exponent = library::BigUint::from_bytes_be(&exponent);
                let modulus = library::BigUint::from_bytes_be(&modulus);
                move || base.modpow(&exponent, &modulus)
            }
        );
    }
}

fn products() {
    for (left, right) in [
        (1, 1),
        (2, 2),
        (4, 4),
        (8, 8),
        (16, 16),
        (32, 32),
        (64, 64),
        (128, 128),
        (256, 256),
        (1024, 1024),
        (256, 16),
        (32, 1),
    ] {
        let (a, b) = (operand(left * 8, 11), operand(right * 8, 12));
        compare!(format!("a * b, {left} by {right} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let b = library::BigUint::from_bytes_be(&b);
            move || &a * &b
        });
    }
    for limbs in [4, 32, 128] {
        let a = operand(limbs * 8, 13);
        compare!(format!("a * a, {limbs} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            move || &a * &a
        });
    }
    let a = operand(32, 14);
    compare!("a.pow(65), 4 limbs", library, {
        let a = library::BigUint::from_bytes_be(&a);
        move || a.pow(65)
    });
}

fn quotients() {
    for (left, right) in [(4, 2), (32, 32), (64, 32), (256, 1), (256, 128)] {
        let (a, b) = (operand(left * 8, 21), operand(right * 8, 1 << 20));
        compare!(format!("a / b, {left} by {right} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let b = library::BigUint::from_bytes_be(&b);
            move || &a / &b
        });
        compare!(format!("a % b, {left} by {right} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let b = library::BigUint::from_bytes_be(&b);
            move || &a % &b
        });
    }
}

fn sums() {
    for limbs in [2, 4, 32] {
        let (mut a, b) = (operand(limbs * 8, 31), operand(limbs * 8, 32));
        a[0] = 0xff;
        compare!(format!("a + b, {limbs} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let b = library::BigUint::from_bytes_be(&b);
            move || &a + &b
        });
        compare!(format!("a - b, {limbs} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let b = library::BigUint::from_bytes_be(&b);
            move || &a - &b
        });
        compare!(format!("BigInt b - a, {limbs} limbs"), library, {
            let a = library::BigInt::from(library::BigUint::from_bytes_be(&a));
            let b = library::BigInt::from(library::BigUint::from_bytes_be(&b));
            move || &b - &a
        });
    }
}

fn inverses() {
    for limbs in [1, 2, 4, 32] {
        let (a, modulus) = (operand(limbs * 8, 71), operand(limbs * 8, 73));
        compare!(format!("modinv, {limbs} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let modulus = library::BigUint::from_bytes_be(&modulus);
            move || a.modinv(&modulus).unwrap()
        });
    }
}

fn bits() {
    for limbs in [2, 32, 256] {
        let (a, b) = (operand(limbs * 8, 81), operand(limbs * 8, 82));
        compare!(format!("a & b, {limbs} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let b = library::BigUint::from_bytes_be(&b);
            move || &a & &b
        });
        compare!(format!("a ^ b, {limbs} limbs"), library, {
            let a = library::BigUint::from_bytes_be(&a);
            let b = library::BigUint::from_bytes_be(&b);
            move || &a ^ &b
        });
        compare!(format!("BigInt -a | b, {limbs} limbs"), library, {
            let a = -library::BigInt::from(library::BigUint::from_bytes_be(&a));
            let b = library::BigInt::from(library::BigUint::from_bytes_be(&b));
            move || &a | &b
        });
    }
}

fn text() {
    for bits in [256, 2048, 16384] {
        let value = operand(bits / 8, 41);
        let decimal = digitan::BigUint::from_bytes_be(&value).to_string();
        compare!(format!("to_string, {bits} bits"), library, {
            let value = library::BigUint::from_bytes_be(&value);
            move || value.to_string()
        });
        compare!(format!("parse decimal, {bits} bits"), library, {
            let decimal = decimal.clone();
            move || decimal.parse::<library::BigUint>().unwrap()
        });
    }
    for bytes in [32, 1024] {
        let value = operand(bytes, 42);
        let digits = digitan::BigUint::from_bytes_be(&value).to_radix_be(58);
        compare!(format!("to_radix_be(58), {bytes} bytes"), library, {
            let value = library::BigUint::from_bytes_be(&value);
            move || value.to_radix_be(58)
        });
        compare!(format!("from_radix_be(58), {bytes} bytes"), library, {
            let digits = digits.clone();
            move || library::BigUint::from_radix_be(&digits, 58).unwrap()
        });
    }
    let value = operand(256, 43);
    compare!("from_bytes_be, 256 bytes", library, {
        let value = value.clone();
        move || library::BigUint::from_bytes_be(&value)
    });
    compare!("to_bytes_be, 256 bytes", library, {
        let value = library::BigUint::from_bytes_be(&value);
        move || value.to_bytes_be()
    });
}

fn roots() {
    for bits in [512, 4096] {
        let value = operand(bits / 8, 51);
        compare!(format!("sqrt, {bits} bits"), library, {
            let value = library::BigUint::from_bytes_be(&value);
            move || value.sqrt()
        });
        compare!(format!("nth_root(3), {bits} bits"), library, {
            let value = library::BigUint::from_bytes_be(&value);
            move || value.nth_root(3)
        });
    }
}

fn loops() {
    for limbs in [1, 2, 4] {
        let (start, factor, modulus) = (
            operand(limbs * 8, 61),
            operand(limbs * 8, 62),
            operand(limbs * 8, 63),
        );
        compare!(
            format!("1000 steps of x = (x * y + 7) % p, {limbs} limbs"),
            library,
            {
                let start = library::BigUint::from_bytes_be(&start);
                let factor = library::BigUint::from_bytes_be(&factor);
                let modulus = library::BigUint::from_bytes_be(&modulus);
                move || (0..1000).fold(start.clone(), |x, _| (x * &factor + 7u8) % &modulus)
            }
        );
        compare!(format!("Euclid with BigInt, {limbs} limbs"), library, {
            let value = library::BigInt::from(library::BigUint::from_bytes_be(&start));
            let modulus = library::BigInt::from(library::BigUint::from_bytes_be(&modulus));
            move || {
                let (mut r, mut next) = (modulus.clone(), value.clone());
                let (mut s, mut after) = (library::BigInt::from(0), library::BigInt::from(1));
                while next != library::BigInt::from(0) {
                    let quotient = &r / &next;
                    let rest = &r - &quotient * &next;
                    r = std::mem::replace(&mut next, rest);
                    let rest = &s - &quotient * &after;
                    s = std::mem::replace(&mut after, rest);
                }
                s
            }
        });
    }
}

fn main() {
    println!("| Operation | digitan | num-bigint | Speed |");
    println!("| --- | ---: | ---: | ---: |");
    powers();
    products();
    quotients();
    sums();
    inverses();
    bits();
    text();
    roots();
    loops();
}
