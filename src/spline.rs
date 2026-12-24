//! Интерполяционный кубический сплайн.
//!
//! На каждом отрезке [xᵢ, xᵢ₊₁], hᵢ = xᵢ₊₁ − xᵢ (обозначения из конспекта):
//!     Sᵢ(x) = aᵢ + bᵢ(x − xᵢ) + cᵢ/2·(x − xᵢ)² + dᵢ/6·(x − xᵢ)³,   i = 0..n−1,
//! то есть aᵢ = S(xᵢ), bᵢ = S′(xᵢ), cᵢ = S″(xᵢ), dᵢ = S‴ на отрезке.

/// Кубический сплайн S ∈ C²[x₀, xₙ].
pub struct CubicSpline {
    x: Vec<f64>,
    a: Vec<f64>,
    b: Vec<f64>,
    c: Vec<f64>,
    d: Vec<f64>,
}

impl CubicSpline {
    /// Сплайн с краевыми условиями S″(x₀) = `left`, S″(xₙ) = `right`.
    /// Для условий из задания f″(a) = f″(b) = 0 используйте `natural`.
    pub fn new(x: &[f64], y: &[f64], left: f64, right: f64) -> Result<Self, String> {
        if x.len() != y.len() {
            return Err(format!(
                "sizes differ: {} nodes, {} values",
                x.len(),
                y.len()
            ));
        }
        if x.len() < 2 {
            return Err(String::from("at least 2 nodes are required"));
        }
        if x.windows(2).any(|w| w[1] <= w[0]) {
            return Err(String::from("nodes must be strictly increasing"));
        }

        let n = x.len() - 1; // число отрезков
        let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
        let delta: Vec<f64> = (0..n).map(|i| (y[i + 1] - y[i]) / h[i]).collect();

        // cᵢ = S″(xᵢ), i = 0..=n. Из условий непрерывности S, S′, S″ получается
        // трёхдиагональная система для внутренних узлов i = 1..n−1:
        //   hᵢ₋₁·cᵢ₋₁ + 2(hᵢ₋₁ + hᵢ)·cᵢ + hᵢ·cᵢ₊₁ = 6(δᵢ − δᵢ₋₁), c₀ = left, cₙ = right
        let mut m = vec![0.; n + 1];
        m[0] = left;
        m[n] = right;

        if n >= 2 {
            let k = n - 1; // число неизвестных
            let mut diag = vec![0.; k];
            let mut upper = vec![0.; k];
            let mut lower = vec![0.; k];
            let mut rhs = vec![0.; k];

            for j in 0..k {
                let i = j + 1;
                lower[j] = h[i - 1];
                diag[j] = 2. * (h[i - 1] + h[i]);
                upper[j] = h[i];
                rhs[j] = 6. * (delta[i] - delta[i - 1]);
            }
            rhs[0] -= lower[0] * left;
            rhs[k - 1] -= upper[k - 1] * right;

            // Метод прогонки (матрица с диагональным преобладанием — устойчив)
            for j in 1..k {
                let w = lower[j] / diag[j - 1];
                diag[j] -= w * upper[j - 1];
                rhs[j] -= w * rhs[j - 1];
            }
            m[k] = rhs[k - 1] / diag[k - 1];
            for j in (0..k - 1).rev() {
                m[j + 1] = (rhs[j] - upper[j] * m[j + 2]) / diag[j];
            }
        }

        // Коэффициенты: a = y, c = S″, d из непрерывности S″, b из S(xᵢ₊₁) = yᵢ₊₁
        let a = y[..n].to_vec();
        let c = m[..n].to_vec();
        let d: Vec<f64> = (0..n).map(|i| (m[i + 1] - m[i]) / h[i]).collect();
        let b: Vec<f64> = (0..n)
            .map(|i| delta[i] - h[i] * (2. * m[i] + m[i + 1]) / 6.)
            .collect();

        Ok(Self {
            x: x.to_vec(),
            a,
            b,
            c,
            d,
        })
    }

    /// Естественный сплайн: S″(x₀) = S″(xₙ) = 0.
    pub fn natural(x: &[f64], y: &[f64]) -> Result<Self, String> {
        Self::new(x, y, 0., 0.)
    }

    /// Номер отрезка, содержащего x (вне [x₀, xₙ] — ближайший крайний).
    fn segment(&self, x: f64) -> usize {
        let n = self.a.len();
        // первый узел > x, минус 1
        let i = self.x.partition_point(|&xi| xi <= x);
        i.saturating_sub(1).min(n - 1)
    }

    /// Значение S(x).
    pub fn eval(&self, x: f64) -> f64 {
        let i = self.segment(x);
        let t = x - self.x[i];
        self.a[i] + t * (self.b[i] + t * (self.c[i] / 2. + t * self.d[i] / 6.))
    }

    /// Значение S′(x).
    pub fn derivative(&self, x: f64) -> f64 {
        let i = self.segment(x);
        let t = x - self.x[i];
        self.b[i] + t * (self.c[i] + t * self.d[i] / 2.)
    }

    /// Значение S″(x).
    pub fn second_derivative(&self, x: f64) -> f64 {
        let i = self.segment(x);
        self.c[i] + self.d[i] * (x - self.x[i])
    }
}

/// Равномерная сетка xᵢ = a + i·h, h = (b − a)/N, i = 0..=N.
pub fn uniform_grid(a: f64, b: f64, n: usize) -> Vec<f64> {
    let h = (b - a) / n as f64;
    let mut x: Vec<f64> = (0..=n).map(|i| a + i as f64 * h).collect();
    x[n] = b; // без накопления погрешности на правом конце
    x
}

const RANDOM_MOD_MUL1: u64 = 0x9E37_79B9_7F4A_7C15;
const RANDOM_MOD_MUL2: u64 = 0x2545_F491_4F6C_DD1D;
const RANDOM_SHIFT1: u64 = 12;
const RANDOM_SHIFT2: u64 = 25;
const RANDOM_SHIFT3: u64 = 27;
const RANDOM_SHIFT4: u64 = 11;
const RANDOM_SHIFT5: u64 = 53;

/// Произвольная неравномерная сетка: N случайных шагов hᵢ (отношение самого
/// большого к самому маленькому не больше 4), сумма шагов = b − a.
/// Генератор детерминирован: один и тот же `seed` даёт одну и ту же сетку.
pub fn random_grid(a: f64, b: f64, n: usize, seed: u64) -> Vec<f64> {
    let mut state = seed.wrapping_mul(RANDOM_MOD_MUL1) | 1;
    let mut next = move || {
        // xorshift64*
        state ^= state >> RANDOM_SHIFT1;
        state ^= state << RANDOM_SHIFT2;
        state ^= state >> RANDOM_SHIFT3;
        let v = state.wrapping_mul(RANDOM_MOD_MUL2);
        (v >> RANDOM_SHIFT4) as f64 / (1u64 << RANDOM_SHIFT5) as f64 // [0, 1)
    };

    let weights: Vec<f64> = (0..n).map(|_| 0.4 + 1.6 * next()).collect(); // [0.4, 2.0)
    let total: f64 = weights.iter().sum();

    let mut x = Vec::with_capacity(n + 1);
    let mut cur = a;
    x.push(cur);
    for w in &weights {
        cur += w / total * (b - a);
        x.push(cur);
    }
    x[n] = b;
    x
}
