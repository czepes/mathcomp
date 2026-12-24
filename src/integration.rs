type Func = fn(f64) -> f64;
type MethodFunc = fn(Func, f64, f64, usize) -> f64;

pub struct Integral {
    pub title: &'static str,
    pub f: Func,
    pub a: f64,
    pub b: f64,
    pub precise: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Method {
    Trapezoid,
    Simpson,
    Lagrange4,
}

impl Method {
    pub const METHODS: [Method; 3] = [Self::Trapezoid, Self::Simpson, Self::Lagrange4];

    pub fn name(&self) -> &'static str {
        match self {
            Self::Trapezoid => "Trapezoidal rule",
            Self::Simpson => "Simpson's rule",
            Self::Lagrange4 => "Lagrange (4 points)",
        }
    }

    pub fn func(&self) -> MethodFunc {
        match self {
            Self::Trapezoid => trapezoid,
            Self::Simpson => simpson,
            Self::Lagrange4 => lagrange4,
        }
    }

    pub fn calc(&self, f: Func, a: f64, b: f64, n: usize) -> f64 {
        self.func()(f, a, b, n)
    }
}

pub fn trapezoid(f: Func, a: f64, b: f64, n: usize) -> f64 {
    let δ = (b - a) / n as f64;
    let mut s = (f(a) + f(b)) * 0.5;
    let sᵢ = |x: f64| f(x);

    for i in 1..n {
        let xᵢ = a + i as f64 * δ;
        s += sᵢ(xᵢ);
    }

    s * δ
}

pub fn simpson(f: Func, a: f64, b: f64, n: usize) -> f64 {
    let δ = (b - a) / n as f64;
    let h = δ / 2.;
    let mut s = 0.;
    let sᵢ = |x: f64| h / 3. * (f(x - h) + 4. * f(x) + f(x + h));

    for i in 0..n {
        let xᵢ = a + (i as f64 + 0.5) * δ;
        s += sᵢ(xᵢ);
    }

    s
}

pub fn lagrange4(f: Func, a: f64, b: f64, n: usize) -> f64 {
    let δ = (b - a) / n as f64;
    let h = δ / 6.;
    let mut s = 0.;
    let sᵢ = |c: f64| 3. * h / 4. * (f(c - 3. * h) + 3. * f(c - h) + 3. * f(c + h) + f(c + 3. * h));

    for i in 0..n {
        let cᵢ = a + (i as f64 + 0.5) * δ;
        s += sᵢ(cᵢ);
    }

    s
}

pub fn runge_order(method: MethodFunc, f: Func, a: f64, b: f64, n1: usize) -> Option<f64> {
    let s1 = method(f, a, b, n1);
    let s2 = method(f, a, b, n1 * 2);
    let s3 = method(f, a, b, n1 * 4);

    let denom = s1 - s2;
    if denom == 0. {
        return None;
    }

    let ratio = ((s2 - s3) / denom).abs();
    if ratio == 0.0 || !ratio.is_finite() {
        return None;
    }

    Some(ratio.log(0.5))
}
