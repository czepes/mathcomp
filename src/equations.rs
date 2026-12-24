pub mod bisection;
pub mod input;
pub mod iterative;

use crate::equations::input::InputLine;

use std::fmt;

#[derive(Debug)]
pub enum Method {
    Bisect,
    Newton,
    NewtonSimple,
    Secant,
}

pub enum Area {
    Above,
    Below,
    Close,
}
impl Area {
    fn at(value: f64, area: f64) -> Self {
        if value >= area {
            return Self::Above;
        }
        if value <= -area {
            return Self::Below;
        }
        Self::Close
    }
}

// Linear equation of the form ax + b = 0
pub struct LinearEquation {
    pub a: f64,
    pub b: f64,
}
impl LinearEquation {
    pub fn new(a: f64, b: f64) -> Self {
        Self { a, b }
    }

    pub fn f(&self, x: f64) -> f64 {
        self.a * x + self.b
    }
}

// Quadratic equation of the form ax² + bx + c = 0
pub struct QuadrEquation {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub prime: LinearEquation,
}
impl QuadrEquation {
    fn new(a: f64, b: f64, c: f64) -> Self {
        let prime = LinearEquation::new(a * 2., b);
        Self { a, b, c, prime }
    }

    fn f(&self, x: f64) -> f64 {
        self.a * x.powi(2) + self.b * x + self.c
    }

    fn discriminant(&self) -> f64 {
        self.b.powi(2) - 4. * self.a * self.c
    }
}

// Cubic equation of the form x³ + ax² + bx + c = 0
pub struct CubicEquation {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub prime: QuadrEquation,
}
impl fmt::Display for CubicEquation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn signed_number(
            f: &mut fmt::Formatter<'_>,
            val: f64,
            coeff: bool,
            first: bool,
        ) -> Result<(), fmt::Error> {
            if first {
                return write!(f, "{val}");
            }

            if val < 0. {
                write!(f, " - ")?;
            } else {
                write!(f, " + ")?;
            }

            let val = val.abs();
            if !coeff || val != 1. {
                write!(f, "{}", val)
            } else {
                Ok(())
            }
        }

        write!(f, "x³")?;
        if self.a != 0. {
            signed_number(f, self.a, true, false)?;
            write!(f, "x²")?;
        }
        if self.b != 0. {
            signed_number(f, self.b, true, false)?;
            write!(f, "x")?;
        }
        if self.c != 0. {
            signed_number(f, self.c, false, false)?;
        }
        write!(f, " = 0")
    }
}
impl CubicEquation {
    pub fn from(line: &InputLine) -> Self {
        let InputLine { a, b, c, .. } = *line;
        Self::new(a, b, c)
    }

    pub fn new(a: f64, b: f64, c: f64) -> Self {
        let prime = QuadrEquation::new(3., a * 2., b);
        Self { a, b, c, prime }
    }

    pub fn f(&self, x: f64) -> f64 {
        x.powi(3) + self.a * x.powi(2) + self.b * x + self.c
    }

    fn at(&self, x: f64, ε: f64) -> Area {
        Area::at(self.f(x), ε)
    }
}
