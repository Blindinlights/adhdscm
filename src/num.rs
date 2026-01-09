use std::fmt::Display;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

#[derive(Clone, Debug, PartialEq)]
pub enum Real {
    Exact(ExactReal),
    Inexact(f64),
}
#[derive(Clone, Debug, PartialEq)]
pub enum ExactReal {
    Int(BigInt),
    Rat(BigRational),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Number {
    Real(Real),
    Complex { re: Real, im: Real },
}
impl ExactReal {
    fn normalize(self) -> ExactReal {
        match self {
            ExactReal::Rat(r) => {
                if *r.denom() == BigInt::one() {
                    ExactReal::Int(r.numer().clone())
                } else {
                    ExactReal::Rat(r)
                }
            }
            x => x,
        }
    }
}

impl Real {
    fn is_zero(&self) -> bool {
        match self {
            Real::Exact(er) => match er {
                ExactReal::Int(i) => i.is_zero(),
                ExactReal::Rat(r) => r.is_zero(),
            },
            Real::Inexact(x) => *x == 0.0,
        }
    }

    fn to_f64_lossy(&self) -> f64 {
        match self {
            Real::Inexact(x) => *x,
            Real::Exact(er) => match er {
                ExactReal::Int(i) => i.to_f64().unwrap_or_else(|| {
                    if i.is_negative() {
                        f64::NEG_INFINITY
                    } else {
                        f64::INFINITY
                    }
                }),
                ExactReal::Rat(r) => r.to_f64().unwrap_or_else(|| {
                    if r.is_negative() {
                        f64::NEG_INFINITY
                    } else {
                        f64::INFINITY
                    }
                }),
            },
        }
    }
}

impl Number {
    pub fn normalize(self) -> Number {
        match self {
            Number::Real(Real::Exact(er)) => Number::Real(Real::Exact(er.normalize())),
            Number::Complex { re, im } if im.is_zero() => Number::Real(re),
            x => x,
        }
    }
    pub fn zero() -> Self {
        todo!()
    }
    pub fn one() -> Self {
        todo!()
    }
}
impl Real {
    fn add(&self, other: &Real) -> Real {
        match (self, other) {
            (Real::Inexact(a), Real::Inexact(b)) => Real::Inexact(a + b),
            (Real::Inexact(a), b) => Real::Inexact(a + b.to_f64_lossy()),
            (a, Real::Inexact(b)) => Real::Inexact(a.to_f64_lossy() + b),
            (Real::Exact(a), Real::Exact(b)) => {
                let r = exact_to_rational(a) + exact_to_rational(b);
                Real::Exact(ExactReal::Rat(r).normalize())
            }
        }
    }
}

fn exact_to_rational(er: &ExactReal) -> BigRational {
    match er {
        ExactReal::Int(i) => BigRational::from_integer(i.clone()),
        ExactReal::Rat(r) => r.clone(),
    }
}

impl Number {
    pub fn from_rational(a: i64, b: i64) -> Self {
        todo!()
    }
    pub fn from_inexact(f: f64) -> Self {
        todo!()
    }
    pub fn from_int(i: i64) -> Self {
        todo!()
    }
    pub fn add(&self, other: &Number) -> Number {
        use Number::*;
        match (self, other) {
            (Real(a), Real(b)) => Real(a.add(b)).normalize(),

            (Complex { re: a_re, im: a_im }, Complex { re: b_re, im: b_im }) => Number::Complex {
                re: a_re.add(b_re),
                im: a_im.add(b_im),
            }
            .normalize(),

            (Complex { re, im }, Real(r)) | (Real(r), Complex { re, im }) => Number::Complex {
                re: re.add(r),
                im: im.clone(),
            }
            .normalize(),
        }
    }
    pub fn neg(&self) -> Self {
        todo!()
    }
}
impl std::ops::Add for Number {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        todo!()
    }
}
impl std::ops::Sub for Number {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        todo!()
    }
}
impl std::ops::Mul for Number {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        todo!()
    }
}
impl std::ops::Div for Number {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        todo!()
    }
}
impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        todo!()
    }
}
impl Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
