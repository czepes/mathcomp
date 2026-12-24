use super::*;

const ITER_LIMIT: usize = 100_000;

pub struct Iterations {
    pub xs: Vec<f64>,
}
impl Iterations {
    pub fn first(&self) -> f64 {
        *self.xs.first().expect("iterations must not be empty")
    }

    pub fn root(&self) -> f64 {
        *self.xs.last().expect("iterations must not be empty")
    }

    pub fn steps(&self) -> usize {
        self.xs.len() - 1
    }
}

impl CubicEquation {
    pub fn theorem(&self, l: f64, r: f64) -> Result<f64, String> {
        let (l, r) = if l <= r { (l, r) } else { (r, l) };
        let prime = &self.prime;
        let prime2 = &prime.prime;

        // 1. f(l) * f(r) < 0 -- different signs
        let sign = self.f(l) * self.f(r);
        if sign >= 0. {
            return Err(format!(
                "Theorem failure on 1: f({l}) * f({r}) = {sign} >= 0"
            ));
        }

        // 2a. ∀x ∈ [l, r] : f'(x) != 0
        let vertex = -prime.b / (2. * prime.a);
        let mut f1_min = prime.f(l).min(prime.f(r));
        let f1_max = prime.f(l).max(prime.f(r));
        if (l..=r).contains(&vertex) {
            f1_min = f1_min.min(prime.f(vertex));
        }
        if f1_min <= 0. && f1_max >= 0. {
            return Err(format!("Theorem failure on 2: ∃x ∈ [{l}, {r}] : f'(x) = 0"));
        }

        // 2b. ∀x ∈ [l, r] : f''(x) != 0
        if prime2.f(l) * prime2.f(r) <= 0. {
            return Err(format!(
                "Theorem failure on 2: ∃x ∈ [{l}, {r}] : f''(x) = 0"
            ));
        }

        // 3. ∃x₀ ∈ [l, r] : f(x₀) * f''(x₀) > 0 -- same sign
        // f(l) and f(r) have different signs /\
        // f''(x) have same sign ∀x ∈ [l, r] =>
        // f * f'' have diffrent sign either at l or r
        [l, r]
            .into_iter()
            .find(|&x| self.f(x) * prime2.f(x) > 0.)
            .ok_or_else(|| format!("Theorem failure on 3: ∀x₀ ∈ [{l}, {r}] : f(x₀) * f''(x₀) <= 0"))
    }

    pub fn newton(&self, x0: f64, ε: f64) -> Result<Iterations, String> {
        let prime = &self.prime;

        self.iterate(vec![x0], ε, |xs| {
            let xn = *xs.last().expect("xs cannot be empty");
            xn - self.f(xn) / prime.f(xn)
        })
    }

    pub fn solve_newton(&self, (l, r): (f64, f64), ε: f64) -> Result<Iterations, String> {
        let x0 = self.theorem(l, r)?;
        self.newton(x0, ε)
    }

    pub fn newton_simple(&self, x0: f64, ε: f64) -> Result<Iterations, String> {
        let prime = &self.prime;

        self.iterate(vec![x0], ε, |xs| {
            let xn = *xs.last().expect("xs cannot be empty");
            xn - self.f(xn) / prime.f(xs[0])
        })
    }

    pub fn solve_newton_simple(&self, (l, r): (f64, f64), ε: f64) -> Result<Iterations, String> {
        let x0 = self.theorem(l, r)?;
        self.newton_simple(x0, ε)
    }

    pub fn secant(&self, x0: f64, x1: f64, ε: f64) -> Result<Iterations, String> {
        self.iterate(vec![x0, x1], ε, |xs| {
            let n = xs.len();
            let (xn, xn1) = (xs[n - 1], xs[n - 2]);
            xn - self.f(xn) * (xn - xn1) / (self.f(xn) - self.f(xn1))
        })
    }

    pub fn solve_secant(&self, (l, r): (f64, f64), ε: f64) -> Result<Iterations, String> {
        let x0 = self.theorem(l, r)?;
        let x1 = if x0 == l { r } else { l };
        self.secant(x0, x1, ε)
    }

    // General cycle for one-step/two-step methods: xₙ₊₁ = next(x₀..xₙ).
    fn iterate(
        &self,
        mut xs: Vec<f64>,
        ε: f64,
        next: impl Fn(&[f64]) -> f64,
    ) -> Result<Iterations, String> {
        loop {
            let x = next(&xs);
            if !x.is_finite() {
                return Err(format!(
                    "iterations broke down at step {}: x = {x}",
                    xs.len()
                ));
            }
            xs.push(x);

            let n = xs.len();
            if (xs[n - 2] - xs[n - 1]).abs() < ε {
                return Ok(Iterations { xs });
            }

            if n > ITER_LIMIT {
                return Err(format!("no convergence in {ITER_LIMIT} iterations"));
            }
        }
    }
}
