# digitan

Arbitrary precision unsigned and signed integers, `BigUint` and `BigInt`, written in safe Rust with no dependencies. The types, their methods, and the errors `ParseBigIntError` and `TryFromBigIntError` carry the names of num-bigint, keep its error messages, and read text by its rules. The crate multiplies with schoolbook, Karatsuba, and Toom-3 products, divides with one-limb and two-limb reciprocals, Knuth's algorithm D, and Burnikel-Ziegler recursion, raises to a power modulo a number in Montgomery form, finds greatest common divisors and modular inverses with Lehmer's algorithm, returns the exact floor of square, cube, and nth roots, and converts between bytes, text, and digits of any radix from 2 to 256.

## Installation

```bash
cargo add digitan
```

## Usage

```rust
use digitan::{BigInt, BigUint, ParseBigIntError};

fn main() -> Result<(), ParseBigIntError> {
    let prime = BigUint::from(2u8).pow(127) - 1u8;
    assert_eq!(BigUint::from(3u8).modpow(&(&prime - 1u8), &prime), BigUint::ONE);

    let n: BigUint = "340282366920938463463374607431768211457".parse()?;
    assert_eq!(n, BigUint::from(u128::MAX) + 2u8);
    assert_eq!(n.to_str_radix(16), "100000000000000000000000000000001");
    assert_eq!(BigUint::from(3365u16).to_radix_be(58), [1, 0, 1]);
    assert_eq!(BigUint::from_radix_be(&[1, 0, 1], 58), Some(BigUint::from(3365u16)));

    assert_eq!((BigUint::from(10u8).pow(40) + 1u8).sqrt(), BigUint::from(10u8).pow(20));
    assert_eq!(BigUint::from(3u8).pow(300).nth_root(3), BigUint::from(3u8).pow(100));

    assert_eq!(BigInt::from(-7) / BigInt::from(2), BigInt::from(-3));
    assert_eq!(BigInt::from(-7) % BigInt::from(2), BigInt::from(-1));
    assert_eq!(BigInt::from(-7) >> 1u8, BigInt::from(-4));
    assert_eq!(BigInt::from(-7) & BigInt::from(12), BigInt::from(8));

    let (quotient, remainder) = n.div_rem(&prime);
    assert_eq!(quotient * &prime + remainder, n);
    assert_eq!(BigUint::from(12u8).gcd(&BigUint::from(18u8)), BigUint::from(6u8));
    assert_eq!(BigUint::from(3u8).modinv(&BigUint::from(11u8)), Some(BigUint::from(4u8)));
    Ok(())
}
```

## Modules

The crate root exports `BigUint`, `BigInt`, `ParseBigIntError`, and `TryFromBigIntError`. The modules that hold them are private, and [docs/architecture.md](https://github.com/riya-amemiya/digitan/blob/main/docs/architecture.md) explains how they work.

| Module  | Contents                                                                                           |
| ------- | -------------------------------------------------------------------------------------------------- |
| `uint`  | `BigUint`, which keeps a value below 2^128 in two `u64` and a larger one in a `Vec<u64>`, its bytes, bits, ordering, and conversions to and from the primitive integers, and `TryFromBigIntError` |
| `int`   | `BigInt`, a sign and a `BigUint` magnitude, whose division truncates toward zero, whose `>>` rounds toward negative infinity, and whose bit operations read a negative value in two's complement |
| `ops`   | The arithmetic, shift, and assignment operators of `BigUint`, `div_rem`, the choice of the division algorithm, and Burnikel-Ziegler recursion |
| `limbs` | Addition, subtraction, schoolbook, Karatsuba, and Toom-3 multiplication and squaring, the reciprocals of one and two limbs, Knuth's algorithm D, and shifts on slices of 64-bit limbs |
| `monty` | `modpow`, with Montgomery reduction for odd moduli and a sliding window over the exponent           |
| `gcd`   | `gcd` and `modinv`, with Lehmer's algorithm above 2^128 and the binary and Euclidean algorithms on `u128` below |
| `bits`  | `&`, `\|`, and `^` of `BigUint` with their assignment operators, `set_bit`, `count_ones`, and `trailing_ones` |
| `roots` | `pow`, and `sqrt`, `cbrt`, and `nth_root`, which return the floor of the root                        |
| `radix` | `from_str_radix`, `to_str_radix`, `parse_bytes`, the digits of radixes 2 to 256, the `Display` and hexadecimal, octal, and binary formats of `BigUint`, and `ParseBigIntError` |

## Development

```bash
cargo test
cargo bench --bench compare
cargo +nightly fuzz run compare
```

The benchmark times each operation with this crate and with num-bigint and prints both times. The fuzz target runs the same operation in both crates and stops when the results differ.

## License

[MIT](https://github.com/riya-amemiya/digitan/blob/main/LICENSE)
