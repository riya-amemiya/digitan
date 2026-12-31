#![no_main]

use std::hash::{DefaultHasher, Hash, Hasher};

use digitan::{BigInt, BigUint};
use libfuzzer_sys::fuzz_target;

type Uint = num_bigint::BigUint;
type Int = num_bigint::BigInt;

const OPERAND: usize = 2560;
const POWER: usize = 128;
const DIVISOR: usize = 256;

fn operand(bytes: &[u8], times: u8) -> Vec<u8> {
    let len = (bytes.len() * (usize::from(times) + 1)).min(OPERAND);
    bytes.iter().copied().cycle().take(len).collect()
}

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn same(ours: &BigUint, theirs: &Uint) {
    let bytes = theirs.to_bytes_be();
    assert_eq!(ours.to_bytes_be(), bytes);
    let rebuilt = BigUint::from_bytes_be(&bytes);
    assert_eq!(*ours, rebuilt);
    assert_eq!(hash(ours), hash(&rebuilt));
}

fn same_signed(ours: &BigInt, theirs: &Int) {
    same(ours.magnitude(), theirs.magnitude());
    assert_eq!(ours.is_negative(), theirs.sign() == num_bigint::Sign::Minus);
}

fn sums(a: &BigUint, b: &BigUint, x: &Uint, y: &Uint) {
    same(&(a + b), &(x + y));
    assert_eq!(a.cmp(b), x.cmp(y));
    if x >= y {
        same(&(a - b), &(x - y));
    } else {
        same(&(b - a), &(y - x));
    }
}

fn products(a: &BigUint, b: &BigUint, x: &Uint, y: &Uint) {
    same(&(a * b), &(x * y));
    same(&(a * a), &(x * x));
}

fn quotients(a: &BigUint, b: &BigUint, x: &Uint, y: &Uint) {
    if *y != Uint::ZERO {
        same(&(a / b), &(x / y));
        same(&(a % b), &(x % y));
        assert_eq!(a.div_rem(b), (a / b, a % b));
    }
}

fn euclid(x: &Uint, y: &Uint) -> Uint {
    let (mut x, mut y) = (x.clone(), y.clone());
    while y != Uint::ZERO {
        let rest = &x % &y;
        x = std::mem::replace(&mut y, rest);
    }
    x
}

fn divisors(first: &[u8], second: &[u8], param: u8) {
    let first = &first[..first.len().min(DIVISOR)];
    let second = &second[..second.len().min(DIVISOR)];
    let (a, b) = (
        BigUint::from_bytes_be(first),
        BigUint::from_bytes_le(second),
    );
    let (x, y) = (Uint::from_bytes_be(first), Uint::from_bytes_le(second));
    let divisor = euclid(&x, &y);
    same(&a.gcd(&b), &divisor);
    same(&(&a * &b).gcd(&(&b * &b)), &(&y * &divisor));
    if y != Uint::ZERO {
        let (a, x) = (BigInt::from(a), Int::from(x));
        let (b, y) = (BigInt::from(b), Int::from(y));
        let (a, x) = if param & 1 == 0 { (a, x) } else { (-a, -x) };
        let (b, y) = if param & 2 == 0 { (b, y) } else { (-b, -y) };
        match (a.modinv(&b), x.modinv(&y)) {
            (Some(ours), Some(_)) if y.bits() == 1 => assert_eq!(ours, BigInt::ZERO),
            (Some(ours), Some(theirs)) => same_signed(&ours, &theirs),
            (ours, theirs) => assert_eq!(ours.is_some(), theirs.is_some()),
        }
    }
}

fn modpow(first: &[u8], second: &[u8], param: u8) {
    let first = &first[..first.len().min(POWER)];
    let second = &second[..second.len().min(POWER)];
    let (exponent, modulus) = second.split_at(second.len() * usize::from(param) / 256);
    if modulus.iter().any(|&byte| byte != 0) {
        same(
            &BigUint::from_bytes_be(first).modpow(
                &BigUint::from_bytes_be(exponent),
                &BigUint::from_bytes_be(modulus),
            ),
            &Uint::from_bytes_be(first).modpow(
                &Uint::from_bytes_be(exponent),
                &Uint::from_bytes_be(modulus),
            ),
        );
    }
}

fn roots(a: &BigUint, x: &Uint, param: u8) {
    same(&a.sqrt(), &x.sqrt());
    same(&a.cbrt(), &x.cbrt());
    let degree = u32::from(param) + 1;
    same(&a.nth_root(degree), &x.nth_root(degree));
    if x.bits() <= 2048 {
        let exponent = u32::from(param % 24);
        same(&a.pow(exponent), &x.pow(exponent));
    }
}

fn shifts(a: &BigUint, x: &Uint, param: u8, second: &[u8]) {
    let amount = u32::from(param) * 32 + u32::from(second.first().map_or(0, |byte| byte % 32));
    same(&(a << amount), &(x << amount));
    same(&(a >> amount), &(x >> amount));
    assert_eq!(a.bits(), x.bits());
    assert_eq!(a.bit(u64::from(amount)), x.bit(u64::from(amount)));
    assert_eq!(a.trailing_zeros(), x.trailing_zeros());
    same_signed(
        &(-BigInt::from(a.clone()) >> amount),
        &(-Int::from(x.clone()) >> amount),
    );
}

fn digits(a: &BigUint, x: &Uint, param: u8, first: &[u8]) {
    let radix = u32::from(param).max(1) + 1;
    let digits = x.to_radix_be(radix);
    assert_eq!(a.to_radix_be(radix), digits);
    assert_eq!(a.to_radix_le(radix), x.to_radix_le(radix));
    assert_eq!(BigUint::from_radix_be(&digits, radix).as_ref(), Some(a));
    match (
        BigUint::from_radix_le(first, radix),
        Uint::from_radix_le(first, radix),
    ) {
        (Some(ours), Some(theirs)) => same(&ours, &theirs),
        (ours, theirs) => assert_eq!(ours.is_some(), theirs.is_some()),
    }
}

fn text(a: &BigUint, x: &Uint, param: u8, payload: &[u8]) {
    let radix = u32::from(param % 35) + 2;
    assert_eq!(a.to_str_radix(radix), x.to_str_radix(radix));
    assert_eq!(format!("{a:>40}"), format!("{x:>40}"));
    assert_eq!(format!("{a:#x} {a:X}"), format!("{x:#x} {x:X}"));
    assert_eq!(format!("{a:o} {a:#b}"), format!("{x:o} {x:#b}"));
    match (
        BigInt::parse_bytes(payload, radix),
        Int::parse_bytes(payload, radix),
    ) {
        (Some(ours), Some(theirs)) => same_signed(&ours, &theirs),
        (ours, theirs) => assert_eq!(ours.is_some(), theirs.is_some()),
    }
    if let Ok(payload) = std::str::from_utf8(payload) {
        match (payload.parse::<BigUint>(), payload.parse::<Uint>()) {
            (Ok(ours), Ok(theirs)) => same(&ours, &theirs),
            (ours, theirs) => assert_eq!(
                ours.map_err(|error| error.to_string()).err(),
                theirs.map_err(|error| error.to_string()).err()
            ),
        }
    }
}

fn signed(a: BigInt, b: BigInt, x: Int, y: Int, param: u8) {
    let (a, x) = if param & 1 == 0 { (a, x) } else { (-a, -x) };
    let (b, y) = if param & 2 == 0 { (b, y) } else { (-b, -y) };
    same_signed(&(&a + &b), &(&x + &y));
    same_signed(&(&a - &b), &(&x - &y));
    same_signed(&(&a * &b), &(&x * &y));
    assert_eq!(a.cmp(&b), x.cmp(&y));
    if y != Int::ZERO {
        same_signed(&(&a / &b), &(&x / &y));
        same_signed(&(&a % &b), &(&x % &y));
        assert_eq!(a.div_rem(&b), (&a / &b, &a % &b));
    }
    assert_eq!(i128::try_from(&a).ok(), i128::try_from(&x).ok());
    assert_eq!(i64::try_from(&b).ok(), i64::try_from(&y).ok());
}

fn bits(a: BigUint, b: BigUint, x: Uint, y: Uint, param: u8, bit: u64) {
    same(&(&a & &b), &(&x & &y));
    same(&(&a | &b), &(&x | &y));
    same(&(&a ^ &b), &(&x ^ &y));
    assert_eq!(a.count_ones(), x.count_ones());
    assert_eq!(a.trailing_ones(), x.trailing_ones());
    let value = param & 4 == 0;
    let (mut ours, mut theirs) = (a.clone(), x.clone());
    ours.set_bit(bit, value);
    theirs.set_bit(bit, value);
    same(&ours, &theirs);
    let (mut a, mut x) = (BigInt::from(a), Int::from(x));
    let (mut b, mut y) = (BigInt::from(b), Int::from(y));
    if param & 1 != 0 {
        (a, x) = (-a, -x);
    }
    if param & 2 != 0 {
        (b, y) = (-b, -y);
    }
    same_signed(&(&a & &b), &(&x & &y));
    same_signed(&(&a | &b), &(&x | &y));
    same_signed(&(&a ^ &b), &(&x ^ &y));
    same_signed(&!&a, &!&x);
    assert_eq!(a.bit(bit), x.bit(bit));
    a.set_bit(bit, value);
    x.set_bit(bit, value);
    same_signed(&a, &x);
}

fn primitives(a: &BigUint, x: &Uint, second: &[u8]) {
    let wide = second
        .iter()
        .take(16)
        .fold(0u128, |acc, &byte| (acc << 8) | u128::from(byte));
    let narrow = second
        .iter()
        .take(8)
        .fold(0u64, |acc, &byte| (acc << 8) | u64::from(byte));
    same(&(a + wide), &(x + wide));
    same(&(a * wide), &(x * wide));
    same(&(a * narrow), &(x * narrow));
    if *x >= Uint::from(wide) {
        same(&(a - wide), &(x - wide));
    }
    if wide != 0 {
        same(&(a / wide), &(x / wide));
        same(&(a % wide), &(x % wide));
    }
    if narrow != 0 {
        same(&(a / narrow), &(x / narrow));
        same(&(a % narrow), &(x % narrow));
    }
    assert_eq!(u128::try_from(a).ok(), u128::try_from(x).ok());
}

fuzz_target!(|data: &[u8]| {
    let Some((&[operation, param, times, others, split], payload)) = data.split_first_chunk()
    else {
        return;
    };
    if payload.len() > OPERAND {
        return;
    }
    let (first, second) = payload.split_at(payload.len() * usize::from(split) / 256);
    let (first, second) = (operand(first, times), operand(second, others));
    let (a, b) = (
        BigUint::from_bytes_be(&first),
        BigUint::from_bytes_le(&second),
    );
    let (x, y) = (Uint::from_bytes_be(&first), Uint::from_bytes_le(&second));
    match operation % 12 {
        0 => sums(&a, &b, &x, &y),
        1 => products(&a, &b, &x, &y),
        2 => quotients(&a, &b, &x, &y),
        3 => modpow(&first, &second, param),
        4 => roots(&a, &x, param),
        5 => shifts(&a, &x, param, &second),
        6 => digits(&a, &x, param, &first),
        7 => text(&a, &x, param, payload),
        8 => signed(a.into(), b.into(), x.into(), y.into(), param),
        9 => primitives(&a, &x, &second),
        10 => divisors(&first, &second, param),
        _ => {
            let bit = first
                .iter()
                .take(2)
                .fold(0, |bit, &byte| bit << 8 | u64::from(byte));
            bits(a, b, x, y, param, bit % 24_000);
        }
    }
});
