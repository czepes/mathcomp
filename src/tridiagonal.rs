pub mod input;

use crate::tridiagonal::input::InputLine;
use std::fmt;

pub struct TridiagData {
    pub n: usize,
    pub a: Vec<f64>,
    pub c: Vec<f64>,
    pub b: Vec<f64>,
    pub f: Vec<f64>,
    pub γ: Option<f64>,
}
impl TridiagData {
    pub fn from(
        &InputLine {
            n,
            a,
            c,
            b,
            f,
            ε,
            γ,
        }: &InputLine,
    ) -> Self {
        // Lower diagonal
        let a = {
            let mut a = vec![a; n];
            a[0] = 0.;
            a
        };

        // Upper diagonal
        let b = {
            let mut b = vec![b; n];
            b[n - 1] = 0.;
            b
        };

        // Central diagonal
        let c = if let Some(γ) = γ {
            let mut c = vec![γ; n];
            for (i, ci) in c.iter_mut().enumerate() {
                *ci += (2 * (i + 1)) as f64;
            }
            c
        } else {
            vec![c; n]
        };

        // Function vector
        let f = if let Some(ε) = ε { f + ε } else { f };
        let f = if let Some(γ) = γ {
            let mut f = vec![γ; n];
            for (i, fi) in f.iter_mut().enumerate() {
                *fi += (2 * (i + 2)) as f64;
            }
            f
        } else {
            vec![f; n]
        };

        Self { n, a, c, b, f, γ }
    }
}
impl fmt::Display for TridiagData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "N = {};", self.n)?;

        if self.n == 0 {
            return Ok(());
        }

        match self.γ {
            None => write!(
                f,
                " a[i] = {}, c[i] = {}, b[i] = {}, f[i] = {};",
                self.a[0], self.c[0], self.b[0], self.f[0]
            ),
            Some(γ) => {
                writeln!(
                    f,
                    " γ = {γ}; a[i] = {}, b[i] = {}; {{",
                    self.a[0], self.b[0]
                )?;
                for i in 0..self.n {
                    writeln!(
                        f,
                        "    c[{}] = {}, f[{}] = {},",
                        i + 1,
                        self.c[i],
                        i + 1,
                        self.f[i]
                    )?;
                }
                write!(f, "}};")
            }
        }
    }
}

pub fn tridiag_algorithm(
    TridiagData { n, a, c, b, f, .. }: &TridiagData,
) -> Result<Vec<f64>, String> {
    // Is alhorithm applicable?
    // [1] ∀i: |c[i]| >= |a[i]| + |b[i]|?
    // [2] ∃i: |c[i]| > |a[i]| + |b[i]|?
    let n = *n;
    let mut strict = false;
    for i in 0..n {
        let (ai, ci, bi) = (a[i].abs(), c[i].abs(), b[i].abs());
        if ci < ai + bi {
            return Err(format!(
                "∃i = {i}: |c[i]|({ci}) < |a[i]|({ai}) + |b[i]|({bi})"
            ));
        }
        if !strict {
            strict = ci > ai + bi;
        }
    }
    if !strict {
        return Err(String::from("!∃i |c[i]| > |a[i]| + |b[i]|"));
    }

    // Apply algorithm
    let mut α = vec![0.; n];
    let mut β = vec![0.; n];

    α[0] = -b[0] / c[0];
    β[0] = f[0] / c[0];
    for i in 1..n {
        let denom = a[i] * α[i - 1] + c[i];
        α[i] = -b[i] / denom;
        β[i] = (f[i] - a[i] * β[i - 1]) / denom;
    }

    let mut x = vec![0.; n];
    x[n - 1] = β[n - 1];
    for i in (0..n - 1).rev() {
        x[i] = α[i] * x[i + 1] + β[i];
    }

    Ok(x)
}
