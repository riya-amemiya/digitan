use digitan::BigUint;

const SEEDS: [u64; 8] = [
    0x9e37_79b9_7f4a_7c15,
    0xbf58_476d_1ce4_e5b9,
    0x94d0_49bb_1331_11eb,
    0x2545_f491_4f6c_dd1d,
    0xd6e8_feb8_6659_fd93,
    0xa076_1d64_78bd_642f,
    0xe703_7ed1_a0b4_28db,
    0x8ebc_6af0_9c88_c6e3,
];

const LENGTHS: [usize; 9] = [1, 2, 3, 4, 5, 8, 17, 40, 130];

fn big(text: &str) -> BigUint {
    text.parse().unwrap()
}

fn hex(text: &str) -> BigUint {
    BigUint::from_str_radix(text, 16).unwrap()
}

fn two_to_the(exponent: u32) -> BigUint {
    BigUint::ONE << exponent
}

fn xorshift(state: u64) -> u64 {
    let a = state ^ (state << 13);
    let b = a ^ (a >> 7);
    b ^ (b << 17)
}

fn operand(seed: u64, limbs: usize) -> BigUint {
    let bytes: Vec<u8> = std::iter::successors(Some(seed), |&state| Some(xorshift(state)))
        .skip(1)
        .take(limbs)
        .flat_map(u64::to_le_bytes)
        .collect();
    BigUint::from_bytes_le(&bytes)
}

fn euclid(a: &BigUint, b: &BigUint) -> BigUint {
    if b.is_zero() {
        a.clone()
    } else {
        euclid(b, &(a % b))
    }
}

fn fibonacci(index: usize) -> (BigUint, BigUint) {
    (0..index).fold((BigUint::ZERO, BigUint::ONE), |(a, b), _| {
        let next = a + &b;
        (b, next)
    })
}

#[test]
fn gcd_of_two_zeros_is_zero() {
    assert_eq!(BigUint::ZERO.gcd(&BigUint::ZERO), BigUint::ZERO);
}

#[test]
fn gcd_with_zero_is_the_other_value() {
    for limbs in LENGTHS {
        let value = operand(SEEDS[0], limbs);
        assert_eq!(value.gcd(&BigUint::ZERO), value);
        assert_eq!(BigUint::ZERO.gcd(&value), value);
    }
}

#[test]
fn gcd_with_one_is_one() {
    for limbs in LENGTHS {
        assert_eq!(operand(SEEDS[0], limbs).gcd(&BigUint::ONE), BigUint::ONE);
    }
}

#[test]
fn gcd_of_a_value_with_itself_is_the_value() {
    for limbs in LENGTHS {
        let value = operand(SEEDS[0], limbs);
        assert_eq!(value.gcd(&value), value);
    }
}

#[test]
fn gcd_of_small_values() {
    for (a, b, gcd) in [
        (12u8, 18u8, 6u8),
        (18, 12, 6),
        (17, 5, 1),
        (48, 64, 16),
        (7, 49, 7),
    ] {
        assert_eq!(
            BigUint::from(a).gcd(&BigUint::from(b)),
            BigUint::from(gcd),
            "{a} {b}"
        );
    }
}

#[test]
fn gcd_keeps_the_common_power_of_two() {
    assert_eq!(
        (two_to_the(100) * 9u8).gcd(&(two_to_the(70) * 15u8)),
        two_to_the(70) * 3u8
    );
    assert_eq!(
        (two_to_the(300) * 9u8).gcd(&(two_to_the(170) * 15u8)),
        two_to_the(170) * 3u8
    );
}

#[test]
fn gcd_of_values_above_two_to_the_64() {
    assert_eq!(
        big("50421000000000000000000000000000000").gcd(&big("82354300000000000000000000")),
        big("1680700000000000000000000")
    );
}

#[test]
fn gcd_of_multiples_of_a_factor_is_the_factor() {
    for limbs in LENGTHS {
        let factor = operand(SEEDS[2], limbs);
        let (a, b) = fibonacci(400);
        assert_eq!((&factor * &a).gcd(&(&factor * &b)), factor, "{limbs}");
        assert_eq!((&factor * 35u8).gcd(&(&factor * 6u8)), factor, "{limbs}");
    }
}

#[test]
fn gcd_of_consecutive_fibonacci_numbers_is_one() {
    for index in [10, 90, 91, 92, 93, 185, 186, 187, 400, 1500] {
        let (a, b) = fibonacci(index);
        assert_eq!(a.gcd(&b), BigUint::ONE, "{index}");
    }
}

#[test]
fn gcd_of_values_one_apart_is_one() {
    for limbs in LENGTHS {
        let value = operand(SEEDS[0], limbs);
        assert_eq!(value.gcd(&(&value + 1u8)), BigUint::ONE, "{limbs}");
    }
}

#[test]
fn gcd_steps_over_quotients_longer_than_a_limb() {
    let factor = operand(SEEDS[3], 3);
    let b = &factor * (two_to_the(400) + 1u8);
    let a = &b * two_to_the(300) + &factor;
    assert_eq!(a.gcd(&b), factor);
}

#[test]
fn gcd_of_powers_of_two_less_one_is_that_of_the_greatest_common_exponent() {
    for (first, second, common) in [(600, 450, 150), (1000, 999, 1), (4096, 640, 128)] {
        assert_eq!(
            (two_to_the(first) - 1u8).gcd(&(two_to_the(second) - 1u8)),
            two_to_the(common) - 1u8,
            "{first} {second}"
        );
    }
}

#[test]
fn gcd_agrees_with_the_algorithm_of_euclid_for_every_pair_of_lengths() {
    for left in LENGTHS {
        for right in LENGTHS {
            let factor = operand(SEEDS[4], left.min(right).div_ceil(2));
            let a = operand(SEEDS[0], left) * &factor;
            let b = operand(SEEDS[1], right) * &factor;
            assert_eq!(a.gcd(&b), euclid(&a, &b), "{left} {right}");
        }
    }
}

#[test]
fn modinv_of_small_values() {
    for (value, modulus, inverse) in [(3u8, 7u8, 5u8), (3, 11, 4), (10, 17, 12), (1, 2, 1)] {
        assert_eq!(
            BigUint::from(value).modinv(&BigUint::from(modulus)),
            Some(BigUint::from(inverse)),
            "{value} {modulus}"
        );
    }
}

#[test]
fn modinv_modulo_values_around_two_to_the_64() {
    let three = BigUint::from(3u8);
    assert_eq!(
        three.modinv(&(two_to_the(64) - 59u8)),
        Some(big("6148914691236517186"))
    );
    assert_eq!(
        three.modinv(&(two_to_the(64) + 13u8)),
        Some(big("6148914691236517210"))
    );
}

#[test]
fn modinv_modulo_a_two_limb_prime() {
    assert_eq!(
        big("1234567890123456789").modinv(&(two_to_the(127) - 1u8)),
        Some(big("109169384470854736827857473962784864975"))
    );
}

#[test]
fn modinv_modulo_a_value_just_above_two_to_the_128() {
    assert_eq!(
        BigUint::from(7u8).modinv(&(two_to_the(128) + 51u8)),
        Some(big("48611766702991209066196372490252601644"))
    );
}

#[test]
fn modinv_modulo_a_four_limb_modulus_matches_the_reference() {
    assert_eq!(
        operand(SEEDS[2], 3).modinv(&(two_to_the(200) + 12345u16)),
        Some(hex("74ee890a0b0e8707cde40a873301bfd637fff1755e29ddec75"))
    );
}

#[test]
fn modinv_agrees_with_the_little_theorem_of_fermat() {
    let prime = two_to_the(521) - 1u16;
    for seed in SEEDS {
        let value = operand(seed, 8);
        assert_eq!(
            value.modinv(&prime),
            Some(value.modpow(&(&prime - 2u8), &prime)),
            "{seed:x}"
        );
    }
}

#[test]
fn modinv_times_the_value_is_one_modulo_the_modulus() {
    for limbs in LENGTHS {
        for seed in SEEDS {
            let modulus = operand(seed, limbs);
            let value = operand(seed.rotate_left(17), limbs + 1);
            match value.modinv(&modulus) {
                Some(inverse) => {
                    assert!(inverse < modulus, "{limbs} {seed:x}");
                    assert_eq!(value * inverse % &modulus, BigUint::ONE, "{limbs} {seed:x}");
                }
                None => assert_ne!(euclid(&value, &modulus), BigUint::ONE, "{limbs} {seed:x}"),
            }
        }
    }
}

#[test]
fn modinv_modulo_a_power_of_two() {
    for exponent in [1, 63, 64, 65, 128, 129, 1000] {
        let modulus = two_to_the(exponent);
        let value = operand(SEEDS[5], 3) | BigUint::ONE;
        let inverse = value.modinv(&modulus).unwrap();
        assert_eq!(value * inverse % modulus, BigUint::ONE, "{exponent}");
    }
}

#[test]
fn modinv_of_a_short_value_modulo_a_long_modulus() {
    let modulus = two_to_the(2000) + 1u8;
    for value in [
        BigUint::from(2u8),
        BigUint::from(3u8).pow(40),
        two_to_the(300),
    ] {
        let inverse = value.modinv(&modulus).unwrap();
        assert_eq!(&value * inverse % &modulus, BigUint::ONE, "{value}");
    }
}

#[test]
fn modinv_of_one_is_one() {
    for limbs in LENGTHS {
        assert_eq!(
            BigUint::ONE.modinv(&operand(SEEDS[0], limbs)),
            Some(BigUint::ONE)
        );
    }
}

#[test]
fn modinv_of_the_modulus_less_one_is_itself() {
    for limbs in LENGTHS {
        let modulus = operand(SEEDS[0], limbs);
        let value = &modulus - 1u8;
        assert_eq!(value.modinv(&modulus), Some(value));
    }
}

#[test]
fn modinv_of_a_value_above_the_modulus_reduces_it() {
    let modulus = operand(SEEDS[0], 4);
    let value = operand(SEEDS[1], 3);
    assert_eq!(
        (&value + &modulus * 12345u16).modinv(&modulus),
        value.modinv(&modulus)
    );
}

#[test]
fn modinv_with_a_common_factor_is_none() {
    assert_eq!(BigUint::from(6u8).modinv(&BigUint::from(9u8)), None);
    for limbs in LENGTHS {
        let factor = operand(SEEDS[6], limbs);
        assert_eq!((&factor * 5u8).modinv(&(&factor * 7u8)), None, "{limbs}");
    }
}

#[test]
fn modinv_of_zero_is_none() {
    for limbs in LENGTHS {
        let modulus = operand(SEEDS[0], limbs);
        assert_eq!(BigUint::ZERO.modinv(&modulus), None);
        assert_eq!((&modulus * 3u8).modinv(&modulus), None);
    }
}

#[test]
fn modinv_modulo_one_is_zero() {
    for value in [BigUint::ZERO, BigUint::from(5u8), operand(SEEDS[0], 4)] {
        assert_eq!(value.modinv(&BigUint::ONE), Some(BigUint::ZERO));
    }
}

#[test]
#[should_panic(expected = "attempt to calculate with zero modulus!")]
fn modinv_modulo_zero_panics() {
    let _ = BigUint::from(3u8).modinv(&BigUint::ZERO);
}
