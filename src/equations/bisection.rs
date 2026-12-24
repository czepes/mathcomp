use super::*;

const MAX_STEPS: usize = 1_000_000_000;

pub struct EquationRoot {
    pub value: f64,
    pub count: u8,
    pub steps: usize,
}
impl fmt::Display for EquationRoot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let EquationRoot {
            value,
            count: multiplicity,
            steps,
        } = *self;

        if multiplicity > 1 {
            write!(f, "{value} (x{multiplicity})")?
        } else {
            write!(f, "{value}")?
        }

        if steps > 0 {
            write!(f, " found in {steps} steps")?
        }

        Ok(())
    }
}

impl CubicEquation {
    pub fn bisect(&self, (lo, hi): (f64, f64), ε: f64) -> EquationRoot {
        let (mut lo, mut hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };

        // Localization
        let to_finite = |end: f64, left: bool| -> f64 {
            let end_sign = self.f(end) >= 0.;
            let mut δ = if left { -1. } else { 1. };
            loop {
                let candidate = end + δ;
                let cand_sign = self.f(candidate) >= 0.;

                if cand_sign != end_sign {
                    return candidate;
                }

                δ *= 2.;
                assert!(
                    δ.is_finite(),
                    "could not bracket a root {} of {end}",
                    if left { "left" } else { "right" }
                );
            }
        };

        if lo.is_infinite() && hi.is_infinite() {
            lo = to_finite(0., true);
            hi = to_finite(0., false);
        } else if lo.is_infinite() {
            lo = to_finite(hi, true);
        } else if hi.is_infinite() {
            hi = to_finite(lo, false);
        }

        // Bisection
        let mut mid;
        let mut iterations = 0;
        let sign_lo = self.f(lo) >= 0.;

        loop {
            mid = (lo + hi) / 2.;
            if matches!(self.at(mid, ε), Area::Close) || (hi - lo).abs() < ε {
                break;
            }

            iterations += 1;
            if iterations > MAX_STEPS {
                panic!("Failed to find root via bisection in {MAX_STEPS} iterations");
            }

            let sign_mid = self.f(mid) >= 0.;
            if sign_mid == sign_lo {
                lo = mid;
            } else {
                hi = mid;
            }
        }

        EquationRoot {
            value: mid,
            count: 1,
            steps: iterations,
        }
    }

    pub fn solve_bisect(&self, ε: f64) -> Vec<EquationRoot> {
        let prime = &self.prime;
        let discriminant = prime.discriminant();

        if discriminant <= ε {
            // Case 1 - Monotonic
            // 1 root of multiplicity 1 or 3

            // The only possible place for a 3 multiplicity
            // is x point, where f'(x) = 0 (crossover point)
            let x = -prime.b / (2. * prime.a);

            // Sign of f' is constant everywhere, except x
            let increasing = prime.f(x + 1.) >= 0.;

            let left = (f64::NEG_INFINITY, x);
            let right = (x, f64::INFINITY);

            let root = match self.at(x, ε) {
                Area::Above => self.bisect(if increasing { left } else { right }, ε),
                Area::Below => self.bisect(if increasing { right } else { left }, ε),
                Area::Close => {
                    // let multiplicity = if self.f(0.).abs() <= ε { 3 } else { 1 };
                    let multiplicity = if discriminant >= -ε { 3 } else { 1 };
                    EquationRoot {
                        value: x,
                        count: multiplicity,
                        steps: 0,
                    }
                }
            };

            Vec::from([root])
        } else {
            // Case 2 - Non-monotonic
            // 2 roots: f'(α) = 0, f'(β) = 0
            let α = (-prime.b - discriminant.sqrt()) / (2. * prime.a);
            let β = (-prime.b + discriminant.sqrt()) / (2. * prime.a);

            let left = (f64::NEG_INFINITY, α);
            let middle = (α, β);
            let right = (β, f64::INFINITY);

            match self.at(α, ε) {
                Area::Above => match self.at(β, ε) {
                    Area::Above => Vec::from([self.bisect(left, ε)]),
                    Area::Below => Vec::from([
                        self.bisect(left, ε),
                        self.bisect(middle, ε),
                        self.bisect(right, ε),
                    ]),
                    Area::Close => Vec::from([
                        self.bisect(left, ε),
                        EquationRoot {
                            value: β,
                            count: 2,
                            steps: 0,
                        },
                    ]),
                },
                Area::Below => match self.at(β, ε) {
                    Area::Below => Vec::from([self.bisect(right, ε)]),
                    _ => {
                        unreachable!(
                            "f(α) must be > f(β); f({α})={:?}, f({β})={:?}",
                            self.f(α),
                            self.f(β)
                        );
                    }
                },
                Area::Close => match self.at(β, ε) {
                    Area::Below => Vec::from([
                        EquationRoot {
                            value: α,
                            count: 2,
                            steps: 0,
                        },
                        self.bisect(right, ε),
                    ]),
                    Area::Close => Vec::from([EquationRoot {
                        value: (α + β) / 2.,
                        count: 3,
                        steps: 0,
                    }]),
                    _ => {
                        unreachable!(
                            "f(α) ≈ 0 forces f(β) < 0;  f({α})={:?}, f({β})={:?}",
                            self.f(α),
                            self.f(β)
                        );
                    }
                },
            }
        }
    }
}
