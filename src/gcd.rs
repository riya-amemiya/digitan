use std::mem;

use crate::limbs;
use crate::ops;
use crate::uint::BigUint;

const COFACTOR_BITS: u32 = 62;

#[derive(Clone, Copy)]
struct Steps {
    larger: [u64; 2],
    smaller: [u64; 2],
    odd: bool,
}

impl Steps {
    const NONE: Self = Self {
        larger: [1, 0],
        smaller: [0, 1],
        odd: false,
    };

    fn push(self, next: [u64; 2]) -> Self {
        Self {
            larger: self.smaller,
            smaller: next,
            odd: !self.odd,
        }
    }

    fn of_tops(mut a: u64, mut b: u64, limit: u64) -> Self {
        let mut steps = Self::NONE;
        while b != 0 {
            let (q, r) = (a / b, a % b);
            let next = [
                steps.larger[0] + q * steps.smaller[0],
                steps.larger[1] + q * steps.smaller[1],
            ];
            if next[1] > limit || r < next[1] || b - r < steps.smaller[1] + next[1] {
                break;
            }
            steps = steps.push(next);
            (a, b) = (b, r);
        }
        steps
    }

    fn of_leading(a: u128, b: u128) -> Self {
        let outer = Self::of_tops((a >> 64) as u64, (b >> 64) as u64, u64::MAX);
        let (a, b) = outer.apply(a, b);
        let shift = a.leading_zeros();
        let limit = (1 << (COFACTOR_BITS - 1)) / outer.smaller[1];
        let inner = Self::of_tops(
            ((a << shift) >> 64) as u64,
            ((b << shift) >> 64) as u64,
            limit,
        );
        let joined = outer.then(inner);
        let (a, b) = inner.apply(a, b);
        let [larger, smaller] = [joined.larger[1], joined.smaller[1]].map(u128::from);
        if b >= smaller && a - b >= larger + smaller {
            joined
        } else {
            outer
        }
    }

    fn of_exact(a: &mut u128, b: &mut u128) -> Self {
        let mut steps = Self::NONE;
        while *b != 0 {
            let (q, r) = div_rem_small(*a, *b);
            let Some(next) = steps.after(q) else {
                break;
            };
            steps = steps.push(next);
            (*a, *b) = (*b, r);
        }
        steps
    }

    fn after(self, q: u128) -> Option<[u64; 2]> {
        let q = u64::try_from(q).ok()?;
        let second = u128::from(self.larger[1]) + u128::from(q) * u128::from(self.smaller[1]);
        (second >> COFACTOR_BITS == 0)
            .then(|| [self.larger[0] + q * self.smaller[0], second as u64])
    }

    fn apply(self, a: u128, b: u128) -> (u128, u128) {
        let [p, q] = self.larger.map(u128::from);
        let [s, t] = self.smaller.map(u128::from);
        let larger = p.wrapping_mul(a).wrapping_sub(q.wrapping_mul(b));
        let smaller = t.wrapping_mul(b).wrapping_sub(s.wrapping_mul(a));
        if self.odd {
            (larger.wrapping_neg(), smaller.wrapping_neg())
        } else {
            (larger, smaller)
        }
    }

    fn then(self, next: Self) -> Self {
        let join = |[p, q]: [u64; 2]| {
            [
                p * self.larger[0] + q * self.smaller[0],
                p * self.larger[1] + q * self.smaller[1],
            ]
        };
        Self {
            larger: join(next.larger),
            smaller: join(next.smaller),
            odd: self.odd != next.odd,
        }
    }

    fn is_none(self) -> bool {
        self.larger[1] == 0
    }

    fn reduce(self, a: &mut BigUint, b: &mut BigUint) {
        let mut x = mem::take(a).into_vec();
        let mut y = mem::take(b).into_vec();
        y.resize(x.len(), 0);
        if self.odd {
            let [p, q] = self.larger;
            let [s, t] = self.smaller;
            cross(&mut y, &mut x, [q, p], [t, s]);
            mem::swap(&mut x, &mut y);
        } else {
            cross(&mut x, &mut y, self.larger, self.smaller);
        }
        *a = BigUint::from_vec(x);
        *b = BigUint::from_vec(y);
    }
}

fn cross(x: &mut [u64], y: &mut [u64], [p, q]: [u64; 2], [s, t]: [u64; 2]) {
    let mut carries = [0i128; 2];
    for (x, y) in x.iter_mut().zip(y) {
        let first = widen(p, *x) - widen(q, *y) + carries[0];
        let second = widen(t, *y) - widen(s, *x) + carries[1];
        *x = first as u64;
        *y = second as u64;
        carries = [first >> 64, second >> 64];
    }
    debug_assert_eq!(carries, [0, 0]);
}

#[inline]
fn widen(a: u64, b: u64) -> i128 {
    (u128::from(a) * u128::from(b)) as i128
}

struct Cofactors {
    larger: Vec<u64>,
    smaller: Vec<u64>,
    negative: bool,
}

impl Cofactors {
    fn new(capacity: usize) -> Self {
        let mut larger = Vec::with_capacity(capacity);
        let mut smaller = Vec::with_capacity(capacity);
        larger.push(0);
        smaller.push(1);
        Self {
            larger,
            smaller,
            negative: true,
        }
    }

    fn apply(&mut self, steps: Steps) {
        let [p, q] = steps.larger;
        let [s, t] = steps.smaller;
        let mut carries = [0u128; 2];
        for (x, y) in self.larger.iter_mut().zip(&mut self.smaller) {
            let sum = |a, b| u128::from(a) * u128::from(*x) + u128::from(b) * u128::from(*y);
            let (first, second) = (sum(p, q) + carries[0], sum(s, t) + carries[1]);
            *x = first as u64;
            *y = second as u64;
            carries = [first >> 64, second >> 64];
        }
        if carries != [0, 0] {
            self.larger.push(carries[0] as u64);
            self.smaller.push(carries[1] as u64);
        }
        self.negative ^= steps.odd;
    }

    fn divide(&mut self, q: &BigUint) {
        let mut next = limbs::add(
            &limbs::mul(&q.limbs(), limbs::trimmed(&self.smaller)),
            limbs::trimmed(&self.larger),
        );
        limbs::trim(&mut next);
        mem::swap(&mut self.larger, &mut self.smaller);
        self.larger.resize(next.len(), 0);
        self.smaller.clear();
        self.smaller.extend_from_slice(&next);
        self.negative = !self.negative;
    }
}

fn leading(limbs: &[u64], len: usize, shift: u32) -> u128 {
    let limb = |i: usize| limbs.get(len - i).copied().map_or(0, u128::from);
    let top = limb(1) << 64 | limb(2);
    if shift == 0 {
        top
    } else {
        top << shift | limb(3) >> (64 - shift)
    }
}

fn step(a: &mut BigUint, b: &mut BigUint, cofactors: Option<&mut Cofactors>) {
    let len = a.len();
    let shift = (len as u64 * 64 - a.bits()) as u32;
    let steps = Steps::of_leading(
        leading(&a.limbs(), len, shift),
        leading(&b.limbs(), len, shift),
    );
    if !steps.is_none() {
        steps.reduce(a, b);
        if let Some(cofactors) = cofactors {
            cofactors.apply(steps);
        }
        return;
    }
    let rest = if let Some(cofactors) = cofactors {
        let (q, rest) = ops::div_rem_ref(a, b);
        cofactors.divide(&q);
        rest
    } else {
        ops::rem_ref(a, b)
    };
    *a = mem::replace(b, rest);
}

fn div_rem_small(a: u128, b: u128) -> (u128, u128) {
    if (a | b) >> 64 == 0 {
        let (a, b) = (a as u64, b as u64);
        (u128::from(a / b), u128::from(a % b))
    } else {
        let q = a / b;
        (q, a - q * b)
    }
}

fn gcd_small(a: u128, b: u128) -> u128 {
    if a == 0 || b == 0 {
        return a | b;
    }
    let shift = (a | b).trailing_zeros();
    let mut a = a >> a.trailing_zeros();
    let mut b = b >> b.trailing_zeros();
    while (a | b) >> 64 != 0 {
        (a, b) = (a.min(b), a.max(b) - a.min(b));
        if b == 0 {
            return a << shift;
        }
        b >>= b.trailing_zeros();
    }
    let (mut a, mut b) = (a as u64, b as u64);
    while a != b {
        (a, b) = (a.min(b), a.max(b) - a.min(b));
        b >>= b.trailing_zeros();
    }
    u128::from(a) << shift
}

fn inverse_small(value: u128, modulus: u128) -> Option<u128> {
    let (mut a, mut b) = (modulus, value);
    let (mut larger, mut smaller) = (0, 1);
    let mut negative = true;
    while b != 0 {
        let (q, r) = div_rem_small(a, b);
        (a, b) = (b, r);
        (larger, smaller) = (smaller, larger + q * smaller);
        negative = !negative;
    }
    (a == 1).then(|| if negative { modulus - larger } else { larger })
}

fn inverse(value: &BigUint, modulus: &BigUint) -> Option<BigUint> {
    let mut a = modulus.clone();
    let mut b = ops::rem_ref(value, modulus);
    let mut cofactors = Cofactors::new(modulus.len() + 1);
    while b.as_small().is_none() {
        step(&mut a, &mut b, Some(&mut cofactors));
    }
    if b.is_zero() {
        return None;
    }
    let (q, rest) = ops::div_rem_ref(&a, &b);
    cofactors.divide(&q);
    let (mut a, mut b) = (b.as_small()?, rest.as_small()?);
    while b != 0 {
        let steps = Steps::of_exact(&mut a, &mut b);
        if steps.is_none() {
            let (q, rest) = div_rem_small(a, b);
            cofactors.divide(&BigUint::from(q));
            (a, b) = (b, rest);
        } else {
            cofactors.apply(steps);
        }
    }
    (a == 1).then(|| {
        let inverse = BigUint::from_vec(cofactors.larger);
        if cofactors.negative {
            ops::sub_ref(modulus, &inverse)
        } else {
            inverse
        }
    })
}

impl BigUint {
    /// Returns the greatest common divisor. That of 0 and a value is the value.
    ///
    /// # Examples
    ///
    /// ```
    /// use digitan::BigUint;
    ///
    /// let n = BigUint::from(48u8);
    /// assert_eq!(n.gcd(&BigUint::from(36u8)), BigUint::from(12u8));
    /// assert_eq!(n.gcd(&BigUint::ZERO), n);
    /// ```
    #[must_use]
    pub fn gcd(&self, other: &Self) -> Self {
        if let (Some(a), Some(b)) = (self.as_small(), other.as_small()) {
            return Self::from(gcd_small(a, b));
        }
        if self.len() < other.len() {
            return other.gcd(self);
        }
        if other.is_zero() {
            return self.clone();
        }
        let mut a = other.clone();
        let mut b = ops::rem_ref(self, other);
        while b.as_small().is_none() {
            step(&mut a, &mut b, None);
        }
        if b.is_zero() {
            return a;
        }
        let rest = ops::rem_ref(&a, &b);
        Self::from(gcd_small(
            b.as_small().unwrap_or(0),
            rest.as_small().unwrap_or(0),
        ))
    }

    /// Returns the number below `modulus` whose product with the value leaves the
    /// remainder 1 in the division by `modulus`, or `None` if the two have a
    /// common divisor other than 1. The modulus 1 gives 0.
    ///
    /// # Panics
    ///
    /// Panics if `modulus` is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use digitan::BigUint;
    ///
    /// let n = BigUint::from(3u8);
    /// assert_eq!(n.modinv(&BigUint::from(11u8)), Some(BigUint::from(4u8)));
    /// assert_eq!(n.modinv(&BigUint::from(12u8)), None);
    /// ```
    #[must_use]
    pub fn modinv(&self, modulus: &Self) -> Option<Self> {
        assert!(
            !modulus.is_zero(),
            "attempt to calculate with zero modulus!"
        );
        if *modulus == Self::ONE {
            return Some(Self::ZERO);
        }
        if let Some(m) = modulus.as_small() {
            let value = ops::rem_ref(self, modulus).as_small()?;
            return inverse_small(value, m).map(Self::from);
        }
        inverse(self, modulus)
    }
}
