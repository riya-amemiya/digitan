use std::cmp::Ordering;
use std::fmt;
use std::iter::{Product, Sum};
use std::ops::{
    Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Div, DivAssign,
    Mul, MulAssign, Neg, Not, Rem, RemAssign, Shl, ShlAssign, Shr, ShrAssign, Sub, SubAssign,
};
use std::str::FromStr;

use crate::bits;
use crate::ops::{self, ShiftAmount};
use crate::radix::ParseBigIntError;
use crate::uint::{BigUint, TryFromBigIntError};

/// A signed integer of any size.
///
/// `From` makes one from a primitive integer or a [`BigUint`], and `parse`
/// reads one from decimal text. `TryFrom` converts it to a primitive integer
/// or a [`BigUint`] and returns a [`TryFromBigIntError`] if the value does not
/// fit. `Default` gives 0.
///
/// # Operators
///
/// `+`, `-`, `*`, `/`, `%`, and their assignment forms take a `BigInt`, a
/// reference to one, or a primitive integer on the right, and `-` also negates
/// a value. `/` rounds toward 0, and the result of `%` has the sign of the left
/// side. `<<`, `>>`, and their assignment forms take a `u8`, `u16`, `u32`,
/// `u64`, `usize`, or `i32`, and `>>` rounds toward negative infinity. `&`, `|`,
/// `^`, and their assignment forms take a `BigInt` or a reference to one. They
/// and `!` read a negative value in two's complement with an endless run of set
/// bits above it, as they do for `i64`.
///
/// # Panics
///
/// - `/`, `%`, `/=`, and `%=` panic if the right side is 0.
/// - `<<`, `>>`, `<<=`, and `>>=` panic if the amount is negative.
/// - An operator whose result does not fit in memory panics or aborts, as
///   growing a [`Vec`] does.
///
/// # Text
///
/// `{}` and `{:?}` write the value in decimal, and `{:x}` and `{:X}` write the
/// sign and the magnitude in hexadecimal. A `#` in the last two adds the prefix
/// `0x` after the sign.
///
/// # Examples
///
/// ```
/// use digitan::BigInt;
///
/// let n = BigInt::from(-7);
/// assert_eq!(&n / 2u8, BigInt::from(-3));
/// assert_eq!(&n % 2u8, BigInt::from(-1));
/// assert_eq!(&n >> 1u8, BigInt::from(-4));
/// assert_eq!(format!("{n:#x}"), "-0x7");
/// ```
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct BigInt {
    negative: bool,
    magnitude: BigUint,
}

impl BigInt {
    /// The value 0.
    pub const ZERO: Self = Self {
        negative: false,
        magnitude: BigUint::ZERO,
    };
    /// The value 1.
    pub const ONE: Self = Self {
        negative: false,
        magnitude: BigUint::ONE,
    };

    fn new(negative: bool, magnitude: BigUint) -> Self {
        Self {
            negative: negative && !magnitude.is_zero(),
            magnitude,
        }
    }

    /// Returns the absolute value.
    #[must_use]
    pub fn magnitude(&self) -> &BigUint {
        &self.magnitude
    }

    /// Returns whether the value is below 0.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// Returns whether the value is 0.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.magnitude.is_zero()
    }

    /// Returns the number of bits of the absolute value, without the sign. It
    /// is 0 for the value 0.
    #[must_use]
    pub fn bits(&self) -> u64 {
        self.magnitude.bits()
    }

    /// Returns whether the bit with the value 2^`bit` is set. A negative value
    /// is read in two's complement, so every bit past those of the magnitude is
    /// set.
    ///
    /// # Examples
    ///
    /// ```
    /// use digitan::BigInt;
    ///
    /// assert!(!BigInt::from(5).bit(1));
    /// assert!(BigInt::from(-5).bit(1));
    /// assert!(BigInt::from(-5).bit(1000));
    /// ```
    #[must_use]
    pub fn bit(&self, bit: u64) -> bool {
        if !self.negative {
            return self.magnitude.bit(bit);
        }
        match self.magnitude.trailing_zeros() {
            Some(zeros) if bit > zeros => !self.magnitude.bit(bit),
            zeros => zeros == Some(bit),
        }
    }

    /// Sets the bit with the value 2^`bit` if `value` is `true` and clears it
    /// otherwise. A negative value is changed in two's complement, and the sign
    /// stays.
    ///
    /// # Panics
    ///
    /// A result that does not fit in memory panics or aborts, as growing a
    /// [`Vec`] does.
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        if self.negative {
            ops::sub_assign_ref(&mut self.magnitude, &BigUint::ONE);
            self.magnitude.set_bit(bit, !value);
            ops::add_assign_ref(&mut self.magnitude, &BigUint::ONE);
        } else {
            self.magnitude.set_bit(bit, value);
        }
    }

    /// Returns the number of zero bits below the lowest bit that is set, or
    /// `None` for the value 0. The sign does not change it.
    #[must_use]
    pub fn trailing_zeros(&self) -> Option<u64> {
        self.magnitude.trailing_zeros()
    }

    /// Returns the quotient `self / other`, rounded toward 0, and the remainder
    /// `self % other`, which has the sign of `self`, from one division.
    ///
    /// # Panics
    ///
    /// Panics if `other` is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use digitan::BigInt;
    ///
    /// let (quotient, remainder) = BigInt::from(-7).div_rem(&BigInt::from(2));
    /// assert_eq!(quotient, BigInt::from(-3));
    /// assert_eq!(remainder, BigInt::from(-1));
    /// ```
    #[must_use]
    pub fn div_rem(&self, other: &Self) -> (Self, Self) {
        let (quotient, remainder) = ops::div_rem_ref(&self.magnitude, &other.magnitude);
        (
            Self::new(self.negative != other.negative, quotient),
            Self::new(self.negative, remainder),
        )
    }

    /// Returns the greatest common divisor, which is never negative. That of 0
    /// and a value is the absolute value.
    #[must_use]
    pub fn gcd(&self, other: &Self) -> Self {
        Self::from(self.magnitude.gcd(&other.magnitude))
    }

    /// Returns the number whose product with the value leaves the remainder 1 in
    /// the division by `modulus`, or `None` if the two have a common divisor
    /// other than 1. The result is from 0 up to `modulus` for a positive
    /// `modulus` and from 0 down to it for a negative one, without `modulus`
    /// itself, so it is 0 for the moduli 1 and -1.
    ///
    /// # Panics
    ///
    /// Panics if `modulus` is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use digitan::BigInt;
    ///
    /// let n = BigInt::from(-3);
    /// assert_eq!(n.modinv(&BigInt::from(7)), Some(BigInt::from(2)));
    /// assert_eq!(n.modinv(&BigInt::from(-7)), Some(BigInt::from(-5)));
    /// ```
    #[must_use]
    pub fn modinv(&self, modulus: &Self) -> Option<Self> {
        let inverse = self.magnitude.modinv(&modulus.magnitude)?;
        let magnitude = if self.negative == modulus.negative || inverse.is_zero() {
            inverse
        } else {
            ops::sub_ref(&modulus.magnitude, &inverse)
        };
        Some(Self::new(modulus.negative, magnitude))
    }

    /// Returns the same value as a [`BigUint`], or `None` if it is negative.
    #[must_use]
    pub fn to_biguint(&self) -> Option<BigUint> {
        (!self.negative).then(|| self.magnitude.clone())
    }

    /// Raises the value to the power `exponent`. The exponent 0 gives 1, also
    /// for the value 0.
    ///
    /// # Panics
    ///
    /// A result that does not fit in memory panics or aborts, as growing a
    /// [`Vec`] does.
    #[must_use]
    pub fn pow(&self, exponent: u32) -> Self {
        Self::new(
            self.negative && exponent % 2 == 1,
            self.magnitude.pow(exponent),
        )
    }

    /// Reads the value from text in the given radix.
    ///
    /// The digits above 9 are letters of either case. One `-` or `+` may come
    /// first, and `_` may stand anywhere after the first digit.
    ///
    /// # Errors
    ///
    /// Returns an error if no digit follows the optional sign, or if the text
    /// holds a character that is not a digit of the radix.
    ///
    /// # Panics
    ///
    /// Panics if `radix` is not from 2 to 36.
    ///
    /// # Examples
    ///
    /// ```
    /// use digitan::BigInt;
    ///
    /// assert_eq!(BigInt::from_str_radix("-ff", 16), Ok(BigInt::from(-255)));
    /// assert!(BigInt::from_str_radix("-", 10).is_err());
    /// ```
    pub fn from_str_radix(s: &str, radix: u32) -> Result<Self, ParseBigIntError> {
        let (negative, digits) = match s.strip_prefix('-') {
            Some(tail) if !tail.starts_with('+') => (true, tail),
            Some(_) => (true, s),
            None => (false, s),
        };
        Ok(Self::new(negative, BigUint::from_str_radix(digits, radix)?))
    }

    /// Reads the value from UTF-8 text as
    /// [`from_str_radix`](Self::from_str_radix) does. It returns `None` for
    /// text that `from_str_radix` refuses and for bytes that are not UTF-8.
    ///
    /// # Panics
    ///
    /// Panics if `buf` is UTF-8 and `radix` is not from 2 to 36.
    #[must_use]
    pub fn parse_bytes(buf: &[u8], radix: u32) -> Option<Self> {
        std::str::from_utf8(buf)
            .ok()
            .and_then(|s| Self::from_str_radix(s, radix).ok())
    }

    /// Writes the value as text in the given radix, with a `-` before a
    /// negative value, lowercase letters for the digits above 9, and no prefix.
    ///
    /// # Panics
    ///
    /// Panics if `radix` is not from 2 to 36.
    #[must_use]
    pub fn to_str_radix(&self, radix: u32) -> String {
        let digits = self.magnitude.to_str_radix(radix);
        if self.negative {
            format!("-{digits}")
        } else {
            digits
        }
    }
}

fn sum(a: &BigInt, negative: bool, b: &BigUint) -> BigInt {
    if a.negative == negative {
        return BigInt::new(negative, ops::add_ref(&a.magnitude, b));
    }
    match a.magnitude.cmp(b) {
        Ordering::Greater => BigInt::new(a.negative, ops::sub_ref(&a.magnitude, b)),
        Ordering::Less => BigInt::new(negative, ops::sub_ref(b, &a.magnitude)),
        Ordering::Equal => BigInt::ZERO,
    }
}

fn sum_assign(a: &mut BigInt, negative: bool, b: &BigUint) {
    if a.negative == negative {
        ops::add_assign_ref(&mut a.magnitude, b);
        return;
    }
    match a.magnitude.cmp(b) {
        Ordering::Greater => ops::sub_assign_ref(&mut a.magnitude, b),
        Ordering::Less => *a = BigInt::new(negative, ops::sub_ref(b, &a.magnitude)),
        Ordering::Equal => *a = BigInt::ZERO,
    }
}

fn product(a: &BigInt, b: &BigInt) -> BigInt {
    BigInt::new(
        a.negative != b.negative,
        ops::mul_ref(&a.magnitude, &b.magnitude),
    )
}

fn quotient(a: &BigInt, b: &BigInt) -> BigInt {
    BigInt::new(
        a.negative != b.negative,
        ops::div_ref(&a.magnitude, &b.magnitude),
    )
}

fn remainder(a: &BigInt, b: &BigInt) -> BigInt {
    BigInt::new(a.negative, ops::rem_ref(&a.magnitude, &b.magnitude))
}

impl Add<&BigInt> for &BigInt {
    type Output = BigInt;

    fn add(self, other: &BigInt) -> BigInt {
        sum(self, other.negative, &other.magnitude)
    }
}

impl Add<BigInt> for &BigInt {
    type Output = BigInt;

    fn add(self, mut other: BigInt) -> BigInt {
        sum_assign(&mut other, self.negative, &self.magnitude);
        other
    }
}

impl Add<&BigInt> for BigInt {
    type Output = BigInt;

    fn add(mut self, other: &BigInt) -> BigInt {
        sum_assign(&mut self, other.negative, &other.magnitude);
        self
    }
}

impl Add<BigInt> for BigInt {
    type Output = BigInt;

    fn add(mut self, other: BigInt) -> BigInt {
        sum_assign(&mut self, other.negative, &other.magnitude);
        self
    }
}

impl Sub<&BigInt> for &BigInt {
    type Output = BigInt;

    fn sub(self, other: &BigInt) -> BigInt {
        sum(self, !other.negative, &other.magnitude)
    }
}

impl Sub<BigInt> for &BigInt {
    type Output = BigInt;

    fn sub(self, other: BigInt) -> BigInt {
        sum(self, !other.negative, &other.magnitude)
    }
}

impl Sub<&BigInt> for BigInt {
    type Output = BigInt;

    fn sub(mut self, other: &BigInt) -> BigInt {
        sum_assign(&mut self, !other.negative, &other.magnitude);
        self
    }
}

impl Sub<BigInt> for BigInt {
    type Output = BigInt;

    fn sub(mut self, other: BigInt) -> BigInt {
        sum_assign(&mut self, !other.negative, &other.magnitude);
        self
    }
}

macro_rules! by_reference {
    ($imp:ident, $method:ident, $func:ident) => {
        impl $imp<&BigInt> for &BigInt {
            type Output = BigInt;

            fn $method(self, other: &BigInt) -> BigInt {
                $func(self, other)
            }
        }

        impl $imp<BigInt> for &BigInt {
            type Output = BigInt;

            fn $method(self, other: BigInt) -> BigInt {
                $func(self, &other)
            }
        }

        impl $imp<&BigInt> for BigInt {
            type Output = BigInt;

            fn $method(self, other: &BigInt) -> BigInt {
                $func(&self, other)
            }
        }

        impl $imp<BigInt> for BigInt {
            type Output = BigInt;

            fn $method(self, other: BigInt) -> BigInt {
                $func(&self, &other)
            }
        }
    };
}

by_reference!(Mul, mul, product);
by_reference!(Div, div, quotient);
by_reference!(Rem, rem, remainder);

impl AddAssign<&BigInt> for BigInt {
    fn add_assign(&mut self, other: &BigInt) {
        sum_assign(self, other.negative, &other.magnitude);
    }
}

impl AddAssign<BigInt> for BigInt {
    fn add_assign(&mut self, other: BigInt) {
        sum_assign(self, other.negative, &other.magnitude);
    }
}

impl SubAssign<&BigInt> for BigInt {
    fn sub_assign(&mut self, other: &BigInt) {
        sum_assign(self, !other.negative, &other.magnitude);
    }
}

impl SubAssign<BigInt> for BigInt {
    fn sub_assign(&mut self, other: BigInt) {
        sum_assign(self, !other.negative, &other.magnitude);
    }
}

macro_rules! assign_by_reference {
    ($imp:ident, $method:ident, $func:ident) => {
        impl $imp<&BigInt> for BigInt {
            fn $method(&mut self, other: &BigInt) {
                *self = $func(self, other);
            }
        }

        impl $imp<BigInt> for BigInt {
            fn $method(&mut self, other: BigInt) {
                *self = $func(self, &other);
            }
        }
    };
}

assign_by_reference!(MulAssign, mul_assign, product);
assign_by_reference!(DivAssign, div_assign, quotient);
assign_by_reference!(RemAssign, rem_assign, remainder);

fn below(value: &BigInt) -> BigUint {
    &value.magnitude - 1u8
}

fn beyond(magnitude: BigUint) -> BigInt {
    BigInt::new(true, magnitude + 1u8)
}

fn conjunction(a: &BigInt, b: &BigInt) -> BigInt {
    match (a.negative, b.negative) {
        (false, false) => BigInt::from(&a.magnitude & &b.magnitude),
        (true, true) => beyond(below(a) | below(b)),
        (true, false) => conjunction(b, a),
        (false, true) => BigInt::from(bits::and_not(a.magnitude.clone(), &below(b))),
    }
}

fn disjunction(a: &BigInt, b: &BigInt) -> BigInt {
    match (a.negative, b.negative) {
        (false, false) => BigInt::from(&a.magnitude | &b.magnitude),
        (true, true) => beyond(below(a) & below(b)),
        (true, false) => disjunction(b, a),
        (false, true) => beyond(bits::and_not(below(b), &a.magnitude)),
    }
}

fn difference(a: &BigInt, b: &BigInt) -> BigInt {
    match (a.negative, b.negative) {
        (false, false) => BigInt::from(&a.magnitude ^ &b.magnitude),
        (true, true) => BigInt::from(below(a) ^ below(b)),
        (true, false) => difference(b, a),
        (false, true) => beyond(&a.magnitude ^ below(b)),
    }
}

by_reference!(BitAnd, bitand, conjunction);
by_reference!(BitOr, bitor, disjunction);
by_reference!(BitXor, bitxor, difference);
assign_by_reference!(BitAndAssign, bitand_assign, conjunction);
assign_by_reference!(BitOrAssign, bitor_assign, disjunction);
assign_by_reference!(BitXorAssign, bitxor_assign, difference);

impl Not for BigInt {
    type Output = BigInt;

    fn not(self) -> BigInt {
        if self.negative {
            BigInt::from(self.magnitude - 1u8)
        } else {
            beyond(self.magnitude)
        }
    }
}

impl Not for &BigInt {
    type Output = BigInt;

    fn not(self) -> BigInt {
        if self.negative {
            BigInt::from(below(self))
        } else {
            BigInt::new(true, &self.magnitude + 1u8)
        }
    }
}

impl Neg for BigInt {
    type Output = BigInt;

    fn neg(self) -> BigInt {
        BigInt::new(!self.negative, self.magnitude)
    }
}

impl Neg for &BigInt {
    type Output = BigInt;

    fn neg(self) -> BigInt {
        BigInt::new(!self.negative, self.magnitude.clone())
    }
}

macro_rules! primitive {
    ($($t:ty),*) => {$(
        impl Add<$t> for BigInt {
            type Output = BigInt;

            fn add(self, other: $t) -> BigInt {
                self + BigInt::from(other)
            }
        }

        impl Add<$t> for &BigInt {
            type Output = BigInt;

            fn add(self, other: $t) -> BigInt {
                self + BigInt::from(other)
            }
        }

        impl Sub<$t> for BigInt {
            type Output = BigInt;

            fn sub(self, other: $t) -> BigInt {
                self - BigInt::from(other)
            }
        }

        impl Sub<$t> for &BigInt {
            type Output = BigInt;

            fn sub(self, other: $t) -> BigInt {
                self - BigInt::from(other)
            }
        }

        impl Mul<$t> for BigInt {
            type Output = BigInt;

            fn mul(self, other: $t) -> BigInt {
                product(&self, &BigInt::from(other))
            }
        }

        impl Mul<$t> for &BigInt {
            type Output = BigInt;

            fn mul(self, other: $t) -> BigInt {
                product(self, &BigInt::from(other))
            }
        }

        impl Div<$t> for BigInt {
            type Output = BigInt;

            fn div(self, other: $t) -> BigInt {
                quotient(&self, &BigInt::from(other))
            }
        }

        impl Div<$t> for &BigInt {
            type Output = BigInt;

            fn div(self, other: $t) -> BigInt {
                quotient(self, &BigInt::from(other))
            }
        }

        impl Rem<$t> for BigInt {
            type Output = BigInt;

            fn rem(self, other: $t) -> BigInt {
                remainder(&self, &BigInt::from(other))
            }
        }

        impl Rem<$t> for &BigInt {
            type Output = BigInt;

            fn rem(self, other: $t) -> BigInt {
                remainder(self, &BigInt::from(other))
            }
        }

        impl AddAssign<$t> for BigInt {
            fn add_assign(&mut self, other: $t) {
                *self += BigInt::from(other);
            }
        }

        impl SubAssign<$t> for BigInt {
            fn sub_assign(&mut self, other: $t) {
                *self -= BigInt::from(other);
            }
        }

        impl MulAssign<$t> for BigInt {
            fn mul_assign(&mut self, other: $t) {
                *self = product(self, &BigInt::from(other));
            }
        }

        impl DivAssign<$t> for BigInt {
            fn div_assign(&mut self, other: $t) {
                *self = quotient(self, &BigInt::from(other));
            }
        }

        impl RemAssign<$t> for BigInt {
            fn rem_assign(&mut self, other: $t) {
                *self = remainder(self, &BigInt::from(other));
            }
        }
    )*};
}

primitive!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

fn shift_right(value: &BigInt, bits: u64) -> BigInt {
    let shifted = ops::shr_ref(&value.magnitude, bits);
    if value.negative
        && value
            .magnitude
            .trailing_zeros()
            .is_some_and(|zeros| zeros < bits)
    {
        BigInt::new(true, shifted + 1u8)
    } else {
        BigInt::new(value.negative, shifted)
    }
}

macro_rules! shifts {
    ($($t:ty),*) => {$(
        impl Shl<$t> for BigInt {
            type Output = BigInt;

            fn shl(self, bits: $t) -> BigInt {
                BigInt::new(self.negative, ops::shl_ref(&self.magnitude, bits.amount()))
            }
        }

        impl Shl<$t> for &BigInt {
            type Output = BigInt;

            fn shl(self, bits: $t) -> BigInt {
                BigInt::new(self.negative, ops::shl_ref(&self.magnitude, bits.amount()))
            }
        }

        impl Shr<$t> for BigInt {
            type Output = BigInt;

            fn shr(self, bits: $t) -> BigInt {
                shift_right(&self, bits.amount())
            }
        }

        impl Shr<$t> for &BigInt {
            type Output = BigInt;

            fn shr(self, bits: $t) -> BigInt {
                shift_right(self, bits.amount())
            }
        }

        impl ShlAssign<$t> for BigInt {
            fn shl_assign(&mut self, bits: $t) {
                *self = BigInt::new(self.negative, ops::shl_ref(&self.magnitude, bits.amount()));
            }
        }

        impl ShrAssign<$t> for BigInt {
            fn shr_assign(&mut self, bits: $t) {
                *self = shift_right(self, bits.amount());
            }
        }
    )*};
}

shifts!(u8, u16, u32, u64, usize, i32);

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (false, false) => self.magnitude.cmp(&other.magnitude),
            (true, true) => other.magnitude.cmp(&self.magnitude),
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
        }
    }
}

macro_rules! from_signed {
    ($($t:ty),*) => {$(
        impl From<$t> for BigInt {
            fn from(value: $t) -> Self {
                Self::new(value < 0, BigUint::from(value.unsigned_abs()))
            }
        }
    )*};
}

from_signed!(i8, i16, i32, i64, i128, isize);

macro_rules! from_unsigned {
    ($($t:ty),*) => {$(
        impl From<$t> for BigInt {
            fn from(value: $t) -> Self {
                Self {
                    negative: false,
                    magnitude: BigUint::from(value),
                }
            }
        }
    )*};
}

from_unsigned!(u8, u16, u32, u64, u128, usize);

impl From<BigUint> for BigInt {
    fn from(magnitude: BigUint) -> Self {
        Self {
            negative: false,
            magnitude,
        }
    }
}

fn negative_i128(magnitude: &BigUint) -> Result<i128, TryFromBigIntError> {
    u128::try_from(magnitude)
        .ok()
        .and_then(|m| 0i128.checked_sub_unsigned(m))
        .ok_or(TryFromBigIntError)
}

impl TryFrom<&BigInt> for i128 {
    type Error = TryFromBigIntError;

    fn try_from(value: &BigInt) -> Result<Self, TryFromBigIntError> {
        if value.negative {
            negative_i128(&value.magnitude)
        } else {
            Self::try_from(&value.magnitude)
        }
    }
}

macro_rules! try_into_signed {
    ($($t:ty),*) => {$(
        impl TryFrom<&BigInt> for $t {
            type Error = TryFromBigIntError;

            fn try_from(value: &BigInt) -> Result<Self, TryFromBigIntError> {
                if value.negative {
                    negative_i128(&value.magnitude)
                        .and_then(|v| <$t>::try_from(v).map_err(|_| TryFromBigIntError))
                } else {
                    <$t>::try_from(&value.magnitude)
                }
            }
        }
    )*};
}

try_into_signed!(i8, i16, i32, i64, isize);

macro_rules! try_into_unsigned {
    ($($t:ty),*) => {$(
        impl TryFrom<&BigInt> for $t {
            type Error = TryFromBigIntError;

            fn try_from(value: &BigInt) -> Result<Self, TryFromBigIntError> {
                if value.negative {
                    Err(TryFromBigIntError)
                } else {
                    <$t>::try_from(&value.magnitude)
                }
            }
        }
    )*};
}

try_into_unsigned!(u8, u16, u32, u64, u128, usize);

macro_rules! try_from_owned {
    ($($t:ty),*) => {$(
        impl TryFrom<BigInt> for $t {
            type Error = TryFromBigIntError;

            fn try_from(value: BigInt) -> Result<Self, TryFromBigIntError> {
                <$t>::try_from(&value)
            }
        }
    )*};
}

try_from_owned!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl TryFrom<&BigInt> for BigUint {
    type Error = TryFromBigIntError;

    fn try_from(value: &BigInt) -> Result<Self, TryFromBigIntError> {
        value.to_biguint().ok_or(TryFromBigIntError)
    }
}

impl TryFrom<BigInt> for BigUint {
    type Error = TryFromBigIntError;

    fn try_from(value: BigInt) -> Result<Self, TryFromBigIntError> {
        if value.negative {
            Err(TryFromBigIntError)
        } else {
            Ok(value.magnitude)
        }
    }
}

impl FromStr for BigInt {
    type Err = ParseBigIntError;

    fn from_str(s: &str) -> Result<Self, ParseBigIntError> {
        Self::from_str_radix(s, 10)
    }
}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(!self.negative, "", &self.magnitude.to_str_radix(10))
    }
}

impl fmt::Debug for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::LowerHex for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(!self.negative, "0x", &self.magnitude.to_str_radix(16))
    }
}

impl fmt::UpperHex for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(
            !self.negative,
            "0x",
            &self.magnitude.to_str_radix(16).to_ascii_uppercase(),
        )
    }
}

impl Sum for BigInt {
    fn sum<I: Iterator<Item = BigInt>>(iter: I) -> Self {
        iter.fold(BigInt::ZERO, |mut acc, x| {
            acc += x;
            acc
        })
    }
}

impl<'a> Sum<&'a BigInt> for BigInt {
    fn sum<I: Iterator<Item = &'a BigInt>>(iter: I) -> Self {
        iter.fold(BigInt::ZERO, |mut acc, x| {
            acc += x;
            acc
        })
    }
}

impl Product for BigInt {
    fn product<I: Iterator<Item = BigInt>>(iter: I) -> Self {
        iter.fold(BigInt::ONE, |acc, x| product(&acc, &x))
    }
}

impl<'a> Product<&'a BigInt> for BigInt {
    fn product<I: Iterator<Item = &'a BigInt>>(iter: I) -> Self {
        iter.fold(BigInt::ONE, |acc, x| product(&acc, x))
    }
}
