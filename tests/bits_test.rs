use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

use digitan::BigUint;

const FIRST: &str = "7b07ce91e590613664f0eeb9026e6076dc1b77ae0bf34dad";
const SECOND: &str = "34295178f6f0a76bcdfd98d3b0bc076a8aa499ea7376232";

fn hex(text: &str) -> BigUint {
    BigUint::from_str_radix(text, 16).unwrap()
}

fn two_to_the(exponent: u32) -> BigUint {
    BigUint::ONE << exponent
}

fn with_bit(mut value: BigUint, bit: u64, set: bool) -> BigUint {
    value.set_bit(bit, set);
    value
}

#[test]
fn and_or_and_xor_of_small_values_agree_with_u128() {
    let values = [0, 1, 0b1100, u128::from(u64::MAX), 1 << 64, u128::MAX];
    for a in values {
        for b in values {
            let (x, y) = (BigUint::from(a), BigUint::from(b));
            assert_eq!(&x & &y, BigUint::from(a & b), "{a} & {b}");
            assert_eq!(&x | &y, BigUint::from(a | b), "{a} | {b}");
            assert_eq!(&x ^ &y, BigUint::from(a ^ b), "{a} ^ {b}");
        }
    }
}

#[test]
fn and_of_three_limb_values_keeps_the_shared_bits() {
    assert_eq!(
        hex(FIRST) & hex(SECOND),
        hex("30284118500003624d0c889020a4076880a418e03334020")
    );
}

#[test]
fn or_of_three_limb_values_joins_the_bits() {
    assert_eq!(
        hex(FIRST) | hex(SECOND),
        hex("7b47df97efff6b76fcffffbd3b6fe076fcbb7fbeaff76fbf")
    );
}

#[test]
fn xor_of_three_limb_values_keeps_the_bits_that_differ() {
    assert_eq!(
        hex(FIRST) ^ hex(SECOND),
        hex("78455b866aff6b40d82f37343965a00074b13e30acc42f9f")
    );
}

#[test]
fn operands_of_different_lengths_combine_in_either_order() {
    let short = BigUint::from(0xf0f0u16);
    let middle = two_to_the(200) + 0xff00u16;
    let long = two_to_the(500) + two_to_the(200) + 0x0ff0u16;
    for (a, b, and, or, xor) in [
        (
            &long,
            &short,
            BigUint::from(0x00f0u8),
            two_to_the(500) + two_to_the(200) + 0xfff0u16,
            two_to_the(500) + two_to_the(200) + 0xff00u16,
        ),
        (
            &long,
            &middle,
            two_to_the(200) + 0x0f00u16,
            two_to_the(500) + two_to_the(200) + 0xfff0u16,
            two_to_the(500) + 0xf0f0u16,
        ),
    ] {
        assert_eq!(a & b, and);
        assert_eq!(b & a, and);
        assert_eq!(a | b, or);
        assert_eq!(b | a, or);
        assert_eq!(a ^ b, xor);
        assert_eq!(b ^ a, xor);
    }
}

#[test]
fn bitwise_operators_with_zero() {
    for value in [BigUint::ZERO, BigUint::from(77u8), hex(FIRST)] {
        assert_eq!(&value & BigUint::ZERO, BigUint::ZERO);
        assert_eq!(&value | BigUint::ZERO, value);
        assert_eq!(BigUint::ZERO ^ &value, value);
    }
}

#[test]
fn xor_of_a_value_with_itself_is_zero() {
    assert!((hex(FIRST) ^ hex(FIRST)).is_zero());
}

#[test]
fn a_result_below_two_to_the_128_equals_the_same_small_value() {
    let state = RandomState::new();
    let small = BigUint::from(12345u16);
    for value in [
        (two_to_the(300) + 12345u16) & (two_to_the(200) + 12345u16),
        (two_to_the(300) + 12345u16) ^ two_to_the(300),
        with_bit(two_to_the(300) + 12345u16, 300, false),
    ] {
        assert_eq!(value, small);
        assert_eq!(state.hash_one(&value), state.hash_one(&small));
    }
}

#[test]
fn bitwise_operators_accept_owned_and_borrowed_operands() {
    for (a, b) in [
        (hex(FIRST), hex(SECOND)),
        (hex(FIRST), two_to_the(400)),
        (two_to_the(400), BigUint::from(3u8)),
        (BigUint::from(3u8), hex(SECOND)),
    ] {
        let and = &a & &b;
        assert_eq!(a.clone() & b.clone(), and);
        assert_eq!(a.clone() & &b, and);
        assert_eq!(&a & b.clone(), and);
        let or = &a | &b;
        assert_eq!(a.clone() | b.clone(), or);
        assert_eq!(a.clone() | &b, or);
        assert_eq!(&a | b.clone(), or);
        let xor = &a ^ &b;
        assert_eq!(a.clone() ^ b.clone(), xor);
        assert_eq!(a.clone() ^ &b, xor);
        assert_eq!(&a ^ b.clone(), xor);
    }
}

#[test]
fn bitwise_assignments_accept_owned_and_borrowed_operands() {
    let mut value = hex(FIRST);
    value &= &hex(SECOND);
    assert_eq!(value, hex(FIRST) & hex(SECOND));
    value |= hex(FIRST);
    assert_eq!(value, hex(FIRST));
    value ^= &hex(SECOND);
    assert_eq!(value, hex(FIRST) ^ hex(SECOND));
    value ^= hex(FIRST);
    assert_eq!(value, hex(SECOND));
    value &= BigUint::from(0xffu8);
    assert_eq!(value, BigUint::from(0x32u8));
    value |= &two_to_the(300);
    assert_eq!(value, two_to_the(300) + 0x32u8);
}

#[test]
fn count_ones_counts_the_set_bits_of_every_limb() {
    assert_eq!(BigUint::ZERO.count_ones(), 0);
    assert_eq!(BigUint::from(0b1011u8).count_ones(), 3);
    assert_eq!(BigUint::from(u128::MAX).count_ones(), 128);
    assert_eq!((two_to_the(1000) - 1u8).count_ones(), 1000);
    assert_eq!((two_to_the(1000) + 1u8).count_ones(), 2);
}

#[test]
fn trailing_ones_counts_up_to_the_lowest_zero_bit() {
    assert_eq!(BigUint::ZERO.trailing_ones(), 0);
    assert_eq!(BigUint::from(0b1011u8).trailing_ones(), 2);
    assert_eq!(BigUint::from(0b1010u8).trailing_ones(), 0);
    for ones in [63, 64, 65, 128, 192, 1000] {
        let value = two_to_the(ones) - 1u8;
        assert_eq!(value.trailing_ones(), u64::from(ones));
        assert_eq!(
            (value + two_to_the(ones + 70)).trailing_ones(),
            u64::from(ones)
        );
    }
}

#[test]
fn set_bit_sets_a_bit_inside_the_value() {
    assert_eq!(with_bit(BigUint::from(8u8), 1, true), BigUint::from(10u8));
    assert_eq!(
        with_bit(two_to_the(300), 70, true),
        two_to_the(300) + two_to_the(70)
    );
}

#[test]
fn set_bit_of_a_set_bit_leaves_the_value() {
    assert_eq!(with_bit(hex(FIRST), 0, true), hex(FIRST));
}

#[test]
fn set_bit_above_the_top_limb_extends_the_value() {
    for bit in [0, 63, 64, 127, 128, 191, 192, 1000] {
        assert_eq!(
            with_bit(BigUint::ZERO, u64::from(bit), true),
            two_to_the(bit),
            "{bit}"
        );
    }
    assert_eq!(
        with_bit(hex(FIRST), 1000, true),
        hex(FIRST) + two_to_the(1000)
    );
}

#[test]
fn set_bit_clears_a_bit_inside_the_value() {
    assert_eq!(with_bit(BigUint::from(10u8), 1, false), BigUint::from(8u8));
    assert_eq!(
        with_bit(two_to_the(300) + two_to_the(70), 70, false),
        two_to_the(300)
    );
}

#[test]
fn set_bit_that_clears_the_top_bit_shortens_the_value() {
    for bit in [0, 63, 64, 127, 128, 191, 192, 1000] {
        assert_eq!(
            with_bit(two_to_the(bit), u64::from(bit), false),
            BigUint::ZERO,
            "{bit}"
        );
    }
}

#[test]
fn set_bit_that_clears_a_bit_above_the_value_leaves_it() {
    assert_eq!(with_bit(BigUint::ONE, u64::MAX, false), BigUint::ONE);
    assert_eq!(with_bit(hex(FIRST), u64::MAX, false), hex(FIRST));
}
