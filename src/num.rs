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
        Number::Real(Real::Exact(ExactReal::Int(BigInt::zero())))
    }
    pub fn one() -> Self {
        Number::Real(Real::Exact(ExactReal::Int(BigInt::one())))
    }
}
impl Real {
    fn add(&self, other: &Real) -> Real {
        match (self, other) {
            (Real::Inexact(a), Real::Inexact(b)) => Real::Inexact(a + b),
            (Real::Inexact(a), b) => Real::Inexact(a + b.to_f64_lossy()),
            (a, Real::Inexact(b)) => Real::Inexact(a.to_f64_lossy() + b),
            (Real::Exact(a), Real::Exact(b)) => {
                let r = exact_to_rational(&a) + exact_to_rational(&b);
                Real::Exact(ExactReal::Rat(r).normalize())
            }
        }
    }

    fn sub(&self, other: &Real) -> Real {
        match (self, other) {
            (Real::Inexact(a), Real::Inexact(b)) => Real::Inexact(a - b),
            (Real::Inexact(a), b) => Real::Inexact(a - b.to_f64_lossy()),
            (a, Real::Inexact(b)) => Real::Inexact(a.to_f64_lossy() - b),
            (Real::Exact(a), Real::Exact(b)) => {
                let r = exact_to_rational(&a) - exact_to_rational(&b);
                Real::Exact(ExactReal::Rat(r).normalize())
            }
        }
    }

    fn neg(&self) -> Real {
        match self {
            Real::Inexact(x) => Real::Inexact(-x),
            Real::Exact(er) => match er {
                ExactReal::Int(i) => Real::Exact(ExactReal::Int(-i.clone())),
                ExactReal::Rat(r) => Real::Exact(ExactReal::Rat(-r.clone())),
            },
        }
    }

    fn mul(&self, other: &Real) -> Real {
        match (self, other) {
            (Real::Inexact(a), Real::Inexact(b)) => Real::Inexact(a * b),
            (Real::Inexact(a), b) => Real::Inexact(a * b.to_f64_lossy()),
            (a, Real::Inexact(b)) => Real::Inexact(a.to_f64_lossy() * b),
            (Real::Exact(a), Real::Exact(b)) => {
                let r = exact_to_rational(&a) * exact_to_rational(&b);
                Real::Exact(ExactReal::Rat(r).normalize())
            }
        }
    }

    fn div(&self, other: &Real) -> Real {
        match (self, other) {
            (Real::Inexact(a), Real::Inexact(b)) => Real::Inexact(a / b),
            (Real::Inexact(a), b) => Real::Inexact(a / b.to_f64_lossy()),
            (a, Real::Inexact(b)) => Real::Inexact(a.to_f64_lossy() / b),
            (Real::Exact(a), Real::Exact(b)) => {
                let r = exact_to_rational(&a) / exact_to_rational(&b);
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
        Number::Real(Real::Exact(ExactReal::Rat(BigRational::new(
            BigInt::from(a),
            BigInt::from(b),
        ))))
    }
    pub fn from_inexact(f: f64) -> Self {
        Number::Real(Real::Inexact(f))
    }
    pub fn from_int(i: i64) -> Self {
        Number::Real(Real::Exact(ExactReal::Int(BigInt::from(i))))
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
        match self {
            Number::Real(r) => Number::Real(r.neg()),
            Number::Complex { re, im } => Number::Complex {
                re: re.neg(),
                im: im.neg(),
            },
        }
    }
}
impl std::ops::Add for Number {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Number::add(&self, &rhs)
    }
}
impl std::ops::Sub for Number {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Number::add(&self, &rhs.neg())
    }
}
impl std::ops::Mul for Number {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        use Number::*;
        match (&self, &rhs) {
            (Real(a), Real(b)) => Real(a.mul(b)).normalize(),
            (Complex { re: a_re, im: a_im }, Complex { re: b_re, im: b_im }) => {
                let re = a_re.mul(b_re).sub(&a_im.mul(b_im));
                let im = a_re.mul(b_im).add(&a_im.mul(b_re));
                Complex { re, im }.normalize()
            }
            (Complex { re, im }, Real(r)) | (Real(r), Complex { re, im }) => Complex {
                re: re.mul(r),
                im: im.mul(r),
            }
            .normalize(),
        }
    }
}
impl std::ops::Div for Number {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        use Number::*;
        match (&self, &rhs) {
            (Real(a), Real(b)) => Real(a.div(b)).normalize(),
            (Complex { re: a_re, im: a_im }, Complex { re: b_re, im: b_im }) => {
                let denom = b_re.mul(b_re).add(&b_im.mul(b_im));
                let re = a_re.mul(b_re).add(&a_im.mul(b_im)).div(&denom);
                let im = a_im.mul(b_re).sub(&a_re.mul(b_im)).div(&denom);
                Complex { re, im }.normalize()
            }
            (Complex { re, im }, Real(r)) => Complex {
                re: re.div(r),
                im: im.div(r),
            }
            .normalize(),
            (Real(r), Complex { re, im }) => {
                let denom = re.mul(re).add(&im.mul(im));
                let re_num = r.mul(re);
                let im_num = r.neg().mul(im);
                Complex {
                    re: re_num.div(&denom),
                    im: im_num.div(&denom),
                }
                .normalize()
            }
        }
    }
}
impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match (self, other) {
            (Number::Real(a), Number::Real(b)) => a.to_f64_lossy().partial_cmp(&b.to_f64_lossy()),
            _ => None,
        }
    }
}
impl Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Number::Real(real) => match real {
                Real::Exact(exact) => match exact {
                    ExactReal::Int(i) => write!(f, "{}", i),
                    ExactReal::Rat(r) => write!(f, "{}/{}", r.numer(), r.denom()),
                },
                Real::Inexact(x) => write!(f, "{}", x),
            },
            Number::Complex { re, im } => {
                match re {
                    Real::Exact(exact) => match exact {
                        ExactReal::Int(i) => write!(f, "{}", i)?,
                        ExactReal::Rat(r) => write!(f, "{}/{}", r.numer(), r.denom())?,
                    },
                    Real::Inexact(x) => write!(f, "{}", x)?,
                }
                if im.is_zero() {
                    return Ok(());
                }
                let sign = if im.to_f64_lossy() < 0.0 { "-" } else { "+" };
                let abs_im = im.to_f64_lossy().abs();
                match im {
                    Real::Exact(exact) => match exact {
                        ExactReal::Int(i) => write!(f, "{}{}i", sign, i.abs()),
                        ExactReal::Rat(r) => {
                            write!(f, "{}{}/{}i", sign, r.numer().abs(), r.denom())
                        }
                    },
                    Real::Inexact(_) => write!(f, "{}{}i", sign, abs_im),
                }
            }
        }
    }
}
