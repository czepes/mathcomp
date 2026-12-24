//! Linear transport on [-5, 30] with fixed initial values at both boundaries.

use std::f64::consts::FRAC_PI_2;

pub const X_MIN: f64 = -5.;
pub const X_MAX: f64 = 30.;
pub const BOUNDARY_TOLERANCE: f64 = 1e-6;

#[derive(Clone, Copy, Debug)]
pub struct Grid {
    h: f64,
    r: f64,
    final_time: f64,
    speed: f64,
    time_step: f64,
    intervals: usize,
}

fn validate_parameters(h: f64, r: f64, final_time: f64, speed: f64) -> Result<(), String> {
    if !h.is_finite() || h <= 0. || !r.is_finite() || r <= 0. {
        return Err("Expected finite h > 0 and r > 0".into());
    }

    if !final_time.is_finite() || final_time < 0. || !speed.is_finite() || speed <= 0. {
        return Err("Expected finite T >= 0 and a > 0".into());
    }

    Ok(())
}

fn interval_count(h: f64) -> Result<usize, String> {
    let count = (X_MAX - X_MIN) / h;
    let rounded = count.round();

    if !count.is_finite() || rounded < 2. || rounded >= (isize::MAX as usize / 8) as f64 {
        return Err(
            "The grid must contain at least two intervals and have a representable size".into(),
        );
    }
    if (count - rounded).abs() > f64::EPSILON * count * 64. {
        return Err("The interval length 35 must be an integer multiple of h".into());
    }
    if X_MIN + h <= X_MIN || X_MAX - h >= X_MAX {
        return Err("The step is too small to distinguish neighboring nodes".into());
    }
    Ok(rounded as usize)
}

impl Grid {
    pub fn new(h: f64, r: f64, final_time: f64, speed: f64) -> Result<Self, String> {
        validate_parameters(h, r, final_time, speed)?;

        let intervals = interval_count(h)?;
        let time_step = r * h / speed;

        if !time_step.is_finite() || time_step <= 0. {
            return Err("The time step r*h/a must be finite and positive".into());
        }

        Ok(Self {
            h,
            r,
            final_time,
            speed,
            time_step,
            intervals,
        })
    }

    pub fn intervals(&self) -> usize {
        self.intervals
    }

    pub fn step(&self) -> f64 {
        self.h
    }

    pub fn courant(&self) -> f64 {
        self.r
    }

    pub fn final_time(&self) -> f64 {
        self.final_time
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn time_step(&self) -> f64 {
        self.time_step
    }

    pub fn x(&self, j: usize) -> f64 {
        assert!(j <= self.intervals);

        if j == self.intervals {
            X_MAX
        } else {
            X_MIN + j as f64 * self.h
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    SmoothStep,
    Bump,
    Step,
}

impl Profile {
    pub const PROFILES: [Self; 3] = [Self::SmoothStep, Self::Bump, Self::Step];

    pub fn name(&self) -> &'static str {
        self.labels().0
    }

    pub fn formula(&self) -> &'static str {
        match self {
            Self::SmoothStep => "ν(x) = {2 if x <= -1; 1 - sin(π*x/2) if -1 < x < 1; 0 if x >= 1}",
            Self::Bump => "ν(x) = 8 / (exp(x) + exp(-x))²",
            Self::Step => "ν(x) = {2 if x < 0; 0 if x >= 0}",
        }
    }

    pub fn file_stem(&self) -> &'static str {
        self.labels().1
    }

    fn labels(&self) -> (&'static str, &'static str) {
        match self {
            Self::SmoothStep => ("Smooth step", "smooth_step"),
            Self::Bump => ("Sech-squared pulse", "bump"),
            Self::Step => ("Discontinuous step", "step"),
        }
    }

    pub fn value(&self, x: f64) -> f64 {
        // 1) ν(x) = { 2,                  x <= -1
        //           { 1 - sin(πx/2), -1 < x < 1
        //           { 0,             1 <= x
        // 2) ν(x) = 8 / (eˣ + e⁻ˣ)²
        // 3) ν(x) = { 2, x < 0
        //           { 0, x >= 0
        match self {
            // 1)
            Self::SmoothStep if x <= -1. => 2.,
            Self::SmoothStep if x >= 1. => 0.,
            Self::SmoothStep => 1. - (FRAC_PI_2 * x).sin(),
            // 2)
            Self::Bump => {
                let e = (-2. * x.abs()).exp();
                8. * e / (1. + e).powi(2)
            }
            // 3)
            Self::Step if x < 0. => 2.,
            Self::Step => 0.,
        }
    }

    pub fn exact(&self, x: f64, time: f64, speed: f64) -> f64 {
        self.value(x - speed * time)
    }

    fn boundary_time(&self, speed: f64) -> f64 {
        let front = match self {
            Self::SmoothStep => 1.,
            Self::Bump => (2. / BOUNDARY_TOLERANCE).sqrt().acosh(),
            Self::Step => 0.,
        };

        (X_MAX - front) / speed
    }
}

#[derive(Debug)]
pub struct Solution {
    pub time: f64,
    pub steps: usize,
    pub stopped_at_boundary: bool,
    pub godunov: Vec<f64>,
    pub lax: Vec<f64>,
    pub implicit: Vec<f64>,
}

fn allocate(len: usize) -> Result<Vec<f64>, String> {
    let mut values = Vec::new();

    values
        .try_reserve_exact(len)
        .map_err(|err| format!("Cannot allocate the transport grid: {err}"))?;
    values.resize(len, 0.);

    Ok(values)
}

fn godunov_step(prev: &[f64], next: &mut [f64], r: f64) {
    let n = prev.len() - 1;

    next[0] = prev[0];
    next[n] = prev[n];

    // uⱼⁿ⁺¹=(1 - r)*uⱼⁿ + r*uⱼ₋₁ⁿ
    for j in 1..n {
        next[j] = prev[j] * (1. - r) + prev[j - 1] * r;
    }
}

fn lax_step(prev: &[f64], next: &mut [f64], r: f64) {
    let n = prev.len() - 1;

    next[0] = prev[0];
    next[n] = prev[n];

    // uⱼⁿ⁺¹ = uⱼ₊₁ⁿ * (1 - r)/2 + uⱼ₋₁ⁿ * (1 + r)/2
    for j in 1..n {
        next[j] = prev[j + 1] * (1. - r) / 2. + prev[j - 1] * (1. + r) / 2.;
    }
}

fn implicit_step(prev: &[f64], next: &mut [f64], upper: &mut [f64], r: f64) {
    let n = prev.len() - 1;
    let q = r / 2.;

    next[0] = prev[0];
    next[n] = prev[n];
    upper[0] = 0.;

    // -r/2 * uⱼ₋₁ⁿ⁺¹ + uⱼⁿ⁺¹ + r/2 * uⱼ₊₁ⁿ⁺¹ = uⱼⁿ
    for j in 1..n {
        let denominator = 1. + q * upper[j - 1];
        let boundary = if j == n - 1 { q * prev[n] } else { 0. };

        upper[j] = q / denominator;
        next[j] = (prev[j] + q * next[j - 1] - boundary) / denominator;
    }
    for j in (1..n - 1).rev() {
        next[j] -= upper[j] * next[j + 1];
    }
}

fn boundary_reached(profile: Profile, godunov: &[f64], lax: &[f64], implicit: &[f64]) -> bool {
    let j = godunov.len() - 2;
    let boundary = profile.value(X_MAX);

    [godunov, lax, implicit]
        .iter()
        .any(|values| (values[j] - boundary).abs() >= BOUNDARY_TOLERANCE)
}

struct Workspace {
    godunov: Vec<f64>,
    lax: Vec<f64>,
    implicit: Vec<f64>,
    next_godunov: Vec<f64>,
    next_lax: Vec<f64>,
    next_implicit: Vec<f64>,
    upper: Vec<f64>,
}

impl Workspace {
    fn new(grid: &Grid, profile: Profile) -> Result<Self, String> {
        let len = grid.intervals + 1;
        let mut godunov = allocate(len)?;

        for (j, value) in godunov.iter_mut().enumerate() {
            *value = profile.value(grid.x(j));
        }

        let mut lax = allocate(len)?;
        lax.copy_from_slice(&godunov);

        let mut implicit = allocate(len)?;
        implicit.copy_from_slice(&godunov);

        Ok(Self {
            godunov,
            lax,
            implicit,
            next_godunov: allocate(len)?,
            next_lax: allocate(len)?,
            next_implicit: allocate(len)?,
            upper: allocate(len)?,
        })
    }
}

fn step_parameters(grid: &Grid, time: f64, target: f64) -> Result<(f64, f64), String> {
    let remaining = target - time;
    let τ = grid.time_step.min(remaining);
    let next_time = if τ == remaining { target } else { time + τ };

    if next_time <= time {
        return Err(format!(
            "The time step cannot advance the calculation at t = {time}"
        ));
    }

    let r = if τ == grid.time_step {
        grid.r
    } else {
        grid.speed * τ / grid.h
    };

    Ok((next_time, r))
}

/// Compute all three schemes at a common time, shortening the last step if needed.
/// Stop when any scheme changes the node next to the right boundary by 1e-6,
/// or when the exact front (the 1e-6 level for the pulse) reaches the boundary.
pub fn solve(grid: &Grid, profile: Profile) -> Result<Solution, String> {
    let Workspace {
        mut godunov,
        mut lax,
        mut implicit,
        mut next_godunov,
        mut next_lax,
        mut next_implicit,
        mut upper,
    } = Workspace::new(grid, profile)?;

    let boundary_time = profile.boundary_time(grid.speed);
    let target = grid.final_time.min(boundary_time);
    let mut time = 0.;
    let mut steps = 0_usize;
    let mut stopped_at_boundary = false;

    while time < target {
        let (next_time, r) = step_parameters(grid, time, target)?;

        godunov_step(&godunov, &mut next_godunov, r);
        lax_step(&lax, &mut next_lax, r);
        implicit_step(&implicit, &mut next_implicit, &mut upper, r);

        if !next_godunov
            .iter()
            .chain(&next_lax)
            .chain(&next_implicit)
            .all(|u| u.is_finite())
        {
            return Err(format!(
                "Non-finite numerical solution at t = {next_time}; check the Godunov & Lax CFL condition r <= 1"
            ));
        }

        std::mem::swap(&mut godunov, &mut next_godunov);
        std::mem::swap(&mut lax, &mut next_lax);
        std::mem::swap(&mut implicit, &mut next_implicit);

        time = next_time;
        steps = steps.checked_add(1).ok_or("Too many time steps")?;

        if boundary_reached(profile, &godunov, &lax, &implicit) || time >= boundary_time {
            stopped_at_boundary = true;
            break;
        }
    }

    Ok(Solution {
        time,
        steps,
        stopped_at_boundary,
        godunov,
        lax,
        implicit,
    })
}
