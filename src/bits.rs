use std::mem;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign};

use crate::uint::{BigUint, Repr, join};

fn low(value: &BigUint) -> u128 {
    match &value.repr {
        Repr::Small(pair) => join(*pair),
        Repr::Large(limbs) => join([limbs[0], limbs[1]]),
    }
}

fn and_ref(a: &BigUint, b: &BigUint) -> BigUint {
    match (&a.repr, &b.repr) {
        (Repr::Large(x), Repr::Large(y)) => {
            BigUint::from_vec(x.iter().zip(y).map(|(x, y)| x & y).collect())
        }
        _ => BigUint::small(low(a) & low(b)),
    }
}

fn and_assign_ref(a: &mut BigUint, b: &BigUint) {
    if let (Repr::Large(x), Repr::Large(y)) = (&mut a.repr, &b.repr) {
        x.truncate(y.len());
        for (x, y) in x.iter_mut().zip(y) {
            *x &= y;
        }
        a.normalize();
        return;
    }
    *a = BigUint::small(low(a) & low(b));
}

pub(crate) fn and_not(mut a: BigUint, b: &BigUint) -> BigUint {
    match &mut a.repr {
        Repr::Small(pair) => BigUint::small(join(*pair) & !low(b)),
        Repr::Large(limbs) => {
            for (x, y) in limbs.iter_mut().zip(b.limbs().iter()) {
                *x &= !y;
            }
            a.normalize();
            a
        }
    }
}

fn combine_assign(a: &mut BigUint, b: &BigUint, op: impl Fn(u64, u64) -> u64) {
    match (&mut a.repr, &b.repr) {
        (Repr::Small([x0, x1]), Repr::Small([y0, y1])) => {
            (*x0, *x1) = (op(*x0, *y0), op(*x1, *y1));
        }
        (Repr::Large(x), Repr::Small(y)) => {
            for (x, y) in x.iter_mut().zip(y) {
                *x = op(*x, *y);
            }
        }
        (Repr::Small(x), Repr::Large(y)) => {
            let mut out = y.clone();
            for (y, x) in out.iter_mut().zip(x) {
                *y = op(*x, *y);
            }
            a.repr = Repr::Large(out);
        }
        (Repr::Large(x), Repr::Large(y)) => {
            let shared = x.len().min(y.len());
            for (x, y) in x.iter_mut().zip(y) {
                *x = op(*x, *y);
            }
            x.extend_from_slice(&y[shared..]);
            a.normalize();
        }
    }
}

fn combine(a: &BigUint, b: &BigUint, op: impl Fn(u64, u64) -> u64) -> BigUint {
    if let (Repr::Small([x0, x1]), Repr::Small([y0, y1])) = (&a.repr, &b.repr) {
        return BigUint {
            repr: Repr::Small([op(*x0, *y0), op(*x1, *y1)]),
        };
    }
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = long.clone();
    combine_assign(&mut out, short, op);
    out
}

fn or_ref(a: &BigUint, b: &BigUint) -> BigUint {
    combine(a, b, |x, y| x | y)
}

fn or_assign_ref(a: &mut BigUint, b: &BigUint) {
    combine_assign(a, b, |x, y| x | y);
}

fn xor_ref(a: &BigUint, b: &BigUint) -> BigUint {
    combine(a, b, |x, y| x ^ y)
}

fn xor_assign_ref(a: &mut BigUint, b: &BigUint) {
    combine_assign(a, b, |x, y| x ^ y);
}

impl BigUint {
    /// Returns the number of bits that are set.
    #[must_use]
    pub fn count_ones(&self) -> u64 {
        self.limbs()
            .iter()
            .map(|limb| u64::from(limb.count_ones()))
            .sum()
    }

    /// Returns the number of set bits below the lowest bit that is not set.
    #[must_use]
    pub fn trailing_ones(&self) -> u64 {
        let limbs = self.limbs();
        let full = limbs.iter().take_while(|&&limb| limb == u64::MAX).count();
        full as u64 * 64
            + limbs
                .get(full)
                .map_or(0, |limb| u64::from(limb.trailing_ones()))
    }

    /// Sets the bit with the value 2^`bit` if `value` is `true` and clears it
    /// otherwise.
    ///
    /// # Panics
    ///
    /// A result that does not fit in memory panics or aborts, as growing a
    /// [`Vec`] does.
    ///
    /// # Examples
    ///
    /// ```
    /// use digitan::BigUint;
    ///
    /// let mut n = BigUint::from(8u8);
    /// n.set_bit(1, true);
    /// assert_eq!(n, BigUint::from(10u8));
    /// n.set_bit(3, false);
    /// assert_eq!(n, BigUint::from(2u8));
    /// ```
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        let index = usize::try_from(bit / 64).unwrap_or(usize::MAX);
        let mask = 1 << (bit % 64);
        if value && index >= self.len().max(2) {
            let mut limbs = mem::take(self).into_vec();
            limbs.resize(index.saturating_add(1), 0);
            self.repr = Repr::Large(limbs);
        }
        let limbs = match &mut self.repr {
            Repr::Small(pair) => pair.as_mut_slice(),
            Repr::Large(limbs) => limbs,
        };
        if let Some(limb) = limbs.get_mut(index) {
            *limb = if value { *limb | mask } else { *limb & !mask };
            self.normalize();
        }
    }
}

macro_rules! bitwise {
    ($imp:ident, $method:ident, $func:ident, $assign_imp:ident, $assign_method:ident, $assign:ident) => {
        impl $imp<&BigUint> for &BigUint {
            type Output = BigUint;

            fn $method(self, other: &BigUint) -> BigUint {
                $func(self, other)
            }
        }

        impl $imp<BigUint> for &BigUint {
            type Output = BigUint;

            fn $method(self, mut other: BigUint) -> BigUint {
                $assign(&mut other, self);
                other
            }
        }

        impl $imp<&BigUint> for BigUint {
            type Output = BigUint;

            fn $method(mut self, other: &BigUint) -> BigUint {
                $assign(&mut self, other);
                self
            }
        }

        impl $imp<BigUint> for BigUint {
            type Output = BigUint;

            fn $method(self, other: BigUint) -> BigUint {
                if self.len() >= other.len() {
                    self.$method(&other)
                } else {
                    other.$method(&self)
                }
            }
        }

        impl $assign_imp<&BigUint> for BigUint {
            fn $assign_method(&mut self, other: &BigUint) {
                $assign(self, other);
            }
        }

        impl $assign_imp<BigUint> for BigUint {
            fn $assign_method(&mut self, other: BigUint) {
                $assign(self, &other);
            }
        }
    };
}

bitwise!(
    BitAnd,
    bitand,
    and_ref,
    BitAndAssign,
    bitand_assign,
    and_assign_ref
);
bitwise!(
    BitOr,
    bitor,
    or_ref,
    BitOrAssign,
    bitor_assign,
    or_assign_ref
);
bitwise!(
    BitXor,
    bitxor,
    xor_ref,
    BitXorAssign,
    bitxor_assign,
    xor_assign_ref
);
