use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use mathcomp::transport::{BOUNDARY_TOLERANCE, Grid, Profile, Solution, X_MAX, X_MIN, solve};
use plotters::{
    coord::{Shift, types::RangedCoordf64},
    prelude::*,
};

#[path = "transport/viewer.rs"]
mod viewer;

const USAGE: &str = "Solve uₜ + a*uₓ = 0 on [-5, 30].
Usage: cargo run --release --bin transport -- [h r T] [output-directory] [--a speed] [--no-gui]
Omit h r T to use defaults; options can be passed on their own.
Defaults: h = 0.1, r = 0.5, T = 5, a = 1, output-directory = data/transport.
Requires finite h > 0, r = a*τ/h > 0, T >= 0, a > 0; 35/h integer >= 2.
Schemes:
    a) Godunov scheme;
    b) Lax-Friedrichs scheme;
    c) Centered-space implicit scheme.
Godunov and Lax are stable for r <= 1; larger r is allowed with a CFL warning.
Both boundary values stay fixed at ν(-5), ν(30).
Stops when a disturbance approaches the right boundary (tolerance 1e-6).";

struct Options {
    grid: Grid,
    directory: PathBuf,
    gui: bool,
}

fn parse_number(value: &str, name: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .map_err(|_| format!("Invalid {name}: {value}"))
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let (h, r, time, extra) = match args {
        extra if extra.first().is_none_or(|arg| arg.starts_with("--")) => (0.1, 0.5, 5., extra),
        [h, r, time, extra @ ..] => (
            parse_number(h, "h")?,
            parse_number(r, "r")?,
            parse_number(time, "T")?,
            extra,
        ),
        _ => return Err(USAGE.into()),
    };

    let (directory, speed, gui) = parse_extra_options(extra)?;

    Ok(Options {
        grid: Grid::new(h, r, time, speed)?,
        directory,
        gui,
    })
}

fn parse_extra_options(args: &[String]) -> Result<(PathBuf, f64, bool), String> {
    let mut directory = None;
    let mut speed = None;
    let mut gui = true;
    let mut rest = args.iter();

    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--no-gui" => gui = false,
            "--a" if speed.is_none() => {
                let value = rest.next().ok_or("Expected a positive speed after --a")?;
                speed = Some(parse_number(value, "a")?);
            }
            value if !value.starts_with('-') && directory.is_none() => {
                directory = Some(PathBuf::from(value));
            }
            _ => return Err(format!("Unexpected argument: {arg}\n{USAGE}")),
        }
    }

    Ok((
        directory.unwrap_or_else(|| PathBuf::from("data/transport")),
        speed.unwrap_or(1.),
        gui,
    ))
}

fn write_table(
    path: &Path,
    grid: &Grid,
    profile: Profile,
    result: &Solution,
) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);

    writeln!(file, "j;x;exact;godunov;lax;implicit")?;

    for j in 0..=grid.intervals() {
        let x = grid.x(j);
        writeln!(
            file,
            "{j};{x:.17e};{:.17e};{:.17e};{:.17e};{:.17e}",
            profile.exact(x, result.time, grid.speed()),
            result.godunov[j],
            result.lax[j],
            result.implicit[j]
        )?;
    }

    file.flush()
}

fn exact_line(profile: Profile, time: f64, speed: f64) -> Vec<(f64, f64)> {
    let front = speed * time;

    if profile == Profile::Step {
        return vec![(X_MIN, 2.), (front, 2.), (front, 0.), (X_MAX, 0.)];
    }

    let mut xs: Vec<_> = (0..=4000)
        .map(|j| X_MIN + (X_MAX - X_MIN) * j as f64 / 4000.)
        .collect();

    xs.extend(
        [front - 1., front, front + 1.]
            .into_iter()
            .filter(|x| (X_MIN..=X_MAX).contains(x)),
    );

    xs.sort_by(f64::total_cmp);

    xs.into_iter()
        .map(|x| (x, profile.exact(x, time, speed)))
        .collect()
}

fn plot_y_range(result: &Solution) -> Result<std::ops::Range<f64>, Box<dyn Error>> {
    let (mut lo, mut hi) = (0_f64, 2_f64);

    for &u in result
        .godunov
        .iter()
        .chain(&result.lax)
        .chain(&result.implicit)
    {
        lo = lo.min(u);
        hi = hi.max(u);
    }

    let pad = ((hi - lo) * 0.08).max(0.1);

    if !(lo - pad).is_finite() || !(hi + pad).is_finite() {
        return Err(
            "Numerical values are too large to plot; reduce r to satisfy the Godunov & Lax CFL condition"
                .into(),
        );
    }

    Ok((lo - pad)..(hi + pad))
}

fn draw_plot<DB>(
    root: &DrawingArea<DB, Shift>,
    grid: &Grid,
    profile: Profile,
    result: &Solution,
) -> Result<(), Box<dyn Error>>
where
    DB: DrawingBackend,
    DB::ErrorType: 'static,
{
    let exact = exact_line(profile, result.time, grid.speed());
    let y_range = plot_y_range(result)?;

    root.fill(&WHITE)?;
    let plot = root.titled(profile.formula(), ("sans-serif", 20))?;

    let mut chart = ChartBuilder::on(&plot)
        .caption(
            format!(
                "{}: h={}, r={}, a={}, t={:.6}",
                profile.name(),
                grid.step(),
                grid.courant(),
                grid.speed(),
                result.time
            ),
            ("sans-serif", 23),
        )
        .margin(15)
        .x_label_area_size(45)
        .y_label_area_size(65)
        .build_cartesian_2d(X_MIN..X_MAX, y_range)?;

    chart
        .configure_mesh()
        .x_desc("x")
        .y_desc("u(t, x)")
        .draw()?;

    draw_solutions(&mut chart, grid, result, exact)?;
    root.present()?;

    Ok(())
}

fn draw_solutions<'a, DB>(
    chart: &mut ChartContext<'a, DB, Cartesian2d<RangedCoordf64, RangedCoordf64>>,
    grid: &Grid,
    result: &Solution,
    exact: Vec<(f64, f64)>,
) -> Result<(), Box<dyn Error>>
where
    DB: DrawingBackend + 'a,
    DB::ErrorType: 'static,
{
    chart
        .draw_series(LineSeries::new(exact, BLACK.stroke_width(2)))?
        .label("Exact: ν(x-a*t) ")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 22, y)], BLACK.stroke_width(2)));

    chart
        .draw_series(
            result
                .godunov
                .iter()
                .enumerate()
                .map(|(j, &u)| Circle::new((grid.x(j), u), 3, RED.filled())),
        )?
        .label("Godunov")
        .legend(|(x, y)| Circle::new((x + 11, y), 4, RED.filled()));

    chart
        .draw_series(
            result
                .lax
                .iter()
                .enumerate()
                .map(|(j, &u)| Cross::new((grid.x(j), u), 3, GREEN.filled())),
        )?
        .label("Lax")
        .legend(|(x, y)| Cross::new((x + 11, y), 4, GREEN.filled()));

    chart
        .draw_series(
            result
                .implicit
                .iter()
                .enumerate()
                .map(|(j, &u)| TriangleMarker::new((grid.x(j), u), 4, BLUE.filled())),
        )?
        .label("Implicit")
        .legend(|(x, y)| TriangleMarker::new((x + 11, y), 5, BLUE.filled()));

    chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.9))
        .border_style(BLACK)
        .draw()?;

    Ok(())
}

fn save_result(
    directory: &Path,
    grid: &Grid,
    profile: Profile,
    result: &Solution,
) -> Result<(), String> {
    fs::create_dir_all(directory).map_err(|err| format!("{}: {err}", directory.display()))?;

    let csv = directory.join(format!("{}.csv", profile.file_stem()));

    write_table(&csv, grid, profile, result).map_err(|err| format!("{}: {err}", csv.display()))?;

    let png = directory.join(format!("{}.png", profile.file_stem()));
    let root = BitMapBackend::new(&png, (1200, 700)).into_drawing_area();

    draw_plot(&root, grid, profile, result).map_err(|err| format!("{}: {err}", png.display()))
}

fn print_result(grid: &Grid, profile: Profile, result: &Solution, directory: &Path) {
    let errors = [&result.godunov, &result.lax, &result.implicit].map(|values| {
        values
            .iter()
            .enumerate()
            .map(|(j, &u)| (u - profile.exact(grid.x(j), result.time, grid.speed())).abs())
            .fold(0., f64::max)
    });

    let reason = if result.stopped_at_boundary {
        "stopped at the right boundary"
    } else {
        "requested time reached"
    };

    println!(
        "[{}]\n  {}\n  actual t = {:.8}, steps = {}, {}\n  max error: Godunov = {:.6e}, Lax = {:.6e}, implicit = {:.6e}\n  out -> {}(.csv, .png)",
        profile.name(),
        profile.formula(),
        result.time,
        result.steps,
        reason,
        errors[0],
        errors[1],
        errors[2],
        directory.join(profile.file_stem()).display()
    );
}

fn run_solver(options: Options) -> Result<(), String> {
    let Options {
        grid,
        directory,
        gui,
    } = options;

    if grid.courant() > 1. {
        eprintln!(
            "Warning: Godunov & Lax CFL condition r <= 1 is violated; their solutions may be unstable."
        );
    }

    println!(
        "[GRID]\n  x = [{X_MIN}, {X_MAX}], h = {}, N = {}, a = {}\n  r = {}, τ = {}, T = {}\n  boundary tolerance = {BOUNDARY_TOLERANCE:e}",
        grid.step(),
        grid.intervals(),
        grid.speed(),
        grid.courant(),
        grid.time_step(),
        grid.final_time()
    );

    if gui {
        return viewer::run_window(grid, directory);
    }

    let results = Profile::PROFILES
        .into_iter()
        .map(|profile| {
            solve(&grid, profile)
                .map(|result| (profile, result))
                .map_err(|err| format!("{}: {err}", profile.name()))
        })
        .collect::<Result<Vec<_>, _>>()?;

    for (profile, result) in &results {
        save_result(&directory, &grid, *profile, result)?;
        print_result(&grid, *profile, result, &directory);
    }

    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();

    if args == ["--help"] || args == ["-h"] {
        println!("{USAGE}");
        return Ok(());
    }

    run_solver(parse_options(&args)?)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transport.rs"]
mod tests;
