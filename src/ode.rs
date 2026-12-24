#[derive(Clone, Copy, Debug)]
pub struct Grid {
    a: f64,
    h: f64,
    intervals: usize,
}

impl Grid {
    pub fn new(a: f64, b: f64, h: f64) -> Result<Self, String> {
        if !a.is_finite() || !b.is_finite() || !h.is_finite() || b <= a || h <= 0. {
            return Err("Expected finite a < b and h > 0".into());
        }

        let count = (b - a) / h;
        let rounded = count.round();

        if !count.is_finite() || rounded < 2. || rounded >= (usize::MAX / 9) as f64 {
            return Err("The grid must contain at least two intervals and fit in memory".into());
        }

        if (count - rounded).abs() > f64::EPSILON * count * 64. {
            return Err("The interval length (b - a) must be an integer multiple of h".into());
        }

        if a + h / 9. <= a || b - h / 9. >= b {
            return Err("The step h/9 is too small to distinguish neighboring nodes".into());
        }

        Ok(Self {
            a,
            h,
            intervals: rounded as usize,
        })
    }

    pub fn intervals(&self) -> usize {
        self.intervals
    }

    pub fn step(&self) -> f64 {
        self.h
    }

    pub fn xⱼ(&self, j: usize) -> f64 {
        assert!(j <= self.intervals);
        self.a + j as f64 * self.h
    }

    fn refined(&self, factor: usize) -> Self {
        Self {
            a: self.a,
            h: self.h / factor as f64,
            intervals: self.intervals * factor,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartMethod {
    Euler,
    Symmetric,
    Compact3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Euler,
    Symmetric,
    Compact4(StartMethod),
}

impl Method {
    pub const METHODS: [Self; 5] = [
        Self::Euler,
        Self::Symmetric,
        Self::Compact4(StartMethod::Euler),
        Self::Compact4(StartMethod::Symmetric),
        Self::Compact4(StartMethod::Compact3),
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Self::Euler => "Euler 1st-order",
            Self::Symmetric => "Symmetric 2nd-order",
            Self::Compact4(StartMethod::Euler) => "Compact 4th-order, 1st-order start",
            Self::Compact4(StartMethod::Symmetric) => "Compact 4th-order, 2nd-order start",
            Self::Compact4(StartMethod::Compact3) => "Compact 4th-order, 3rd-order start",
        }
    }

    pub fn file_stem(&self) -> &'static str {
        match self {
            Self::Euler => "euler",
            Self::Symmetric => "symmetric",
            Self::Compact4(StartMethod::Euler) => "compact4_start1",
            Self::Compact4(StartMethod::Symmetric) => "compact4_start2",
            Self::Compact4(StartMethod::Compact3) => "compact4_start3",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub j: usize,
    pub x: f64,
    pub exact: f64,
    pub error: f64,
    pub order: Option<f64>,
}

pub fn exact(x: f64) -> f64 {
    x.sin().exp()
}

fn allocate<T>(len: usize) -> Result<Vec<T>, String> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(len)
        .map_err(|err| format!("Cannot allocate the grid: {err}"))?;
    Ok(values)
}

fn try_divide(numerator: f64, denominator: f64, x: f64) -> Result<f64, String> {
    if denominator == 0. {
        return Err(format!("Singular difference equation at x = {x}"));
    }
    let value = numerator / denominator;
    if !value.is_finite() {
        return Err(format!("Non-finite numerical solution at x = {x}"));
    }
    Ok(value)
}

fn euler_step(xⱼ: f64, h: f64, yⱼ: f64) -> Result<f64, String> {
    try_divide((1. + h * xⱼ.cos()) * yⱼ, 1., xⱼ + h)
}

fn symmetric_step(xⱼ: f64, xⱼₙ: f64, h: f64, yⱼ: f64) -> Result<f64, String> {
    let numerator = (1. + h * xⱼ.cos() / 2.) * yⱼ;
    let denominator = 1. - h * xⱼₙ.cos() / 2.;
    try_divide(numerator, denominator, xⱼₙ)
}

fn compact3_step(
    xⱼₚ: f64, xⱼ: f64, xⱼₙ: f64, h: f64, yⱼₚ: f64
) -> Result<f64, String> {
    let cⱼₚ = xⱼₚ.cos();
    let cⱼ = xⱼ.cos();
    let cⱼₙ = xⱼₙ.cos();
    let numerator = (12. + 5. * h * (cⱼₚ - cⱼₙ) - 2. * h * h * cⱼₚ * cⱼₙ) * yⱼₚ;
    let denominator = 12. - 4. * h * (2. * cⱼ + cⱼₙ) + 4. * h * h * cⱼ * cⱼₙ;
    try_divide(numerator, denominator, xⱼ)
}

fn compact4_step(
    xⱼₚ: f64, xⱼ: f64, xⱼₙ: f64, h: f64, yⱼₚ: f64, yⱼ: f64
) -> Result<f64, String> {
    let cⱼₚ = xⱼₚ.cos();
    let cⱼ = xⱼ.cos();
    let cⱼₙ = xⱼₙ.cos();
    let numerator = (4. * h * cⱼ) * yⱼ + (3. + h * cⱼₚ) * yⱼₚ;
    let denominator = 3. - h * cⱼₙ;
    try_divide(numerator, denominator, xⱼₙ)
}

fn first_step(grid: &Grid, y0: f64, start: StartMethod) -> Result<f64, String> {
    match start {
        StartMethod::Euler => euler_step(grid.xⱼ(0), grid.h, y0),
        StartMethod::Symmetric => symmetric_step(grid.xⱼ(0), grid.xⱼ(1), grid.h, y0),
        StartMethod::Compact3 => compact3_step(grid.xⱼ(0), grid.xⱼ(1), grid.xⱼ(2), grid.h, y0),
    }
}

pub fn solve(grid: &Grid, method: Method) -> Result<Vec<f64>, String> {
    let mut y = allocate(grid.intervals + 1)?;
    y.push(exact(grid.a));

    match method {
        Method::Euler => {
            for j in 0..grid.intervals {
                y.push(euler_step(grid.xⱼ(j), grid.h, y[j])?);
            }
        }
        Method::Symmetric => {
            for j in 0..grid.intervals {
                y.push(symmetric_step(grid.xⱼ(j), grid.xⱼ(j + 1), grid.h, y[j])?);
            }
        }
        Method::Compact4(start) => {
            y.push(first_step(grid, y[0], start)?);
            for j in 1..grid.intervals {
                y.push(compact4_step(
                    grid.xⱼ(j - 1),
                    grid.xⱼ(j),
                    grid.xⱼ(j + 1),
                    grid.h,
                    y[j - 1],
                    y[j],
                )?);
            }
        }
    }
    Ok(y)
}

fn runge_order(coarse: f64, medium: f64, fine: f64) -> Option<f64> {
    let denominator = (coarse - medium).abs();
    let numerator = (medium - fine).abs();

    if denominator == 0. || numerator == 0. {
        return None;
    }

    let order = (denominator.ln() - numerator.ln()) / 3f64.ln();
    order.is_finite().then_some(order)
}

pub fn analyze(grid: &Grid, method: Method) -> Result<Vec<Row>, String> {
    let coarse = solve(grid, method)?;
    let medium = solve(&grid.refined(3), method)?;
    let fine = solve(&grid.refined(9), method)?;

    let mut rows = allocate(grid.intervals + 1)?;

    for j in 0..=grid.intervals {
        let x = grid.xⱼ(j);
        let exact = exact(x);
        rows.push(Row {
            j,
            x,
            exact,
            error: (exact - coarse[j]).abs(),
            order: runge_order(coarse[j], medium[3 * j], fine[9 * j]),
        });
    }
    Ok(rows)
}
