#![allow(mixed_script_confusables, confusable_idents, uncommon_codepoints)]

use std::{
    env,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use mathcomp::ode::{Grid, Method, Row, analyze};

const USAGE: &str = "Solve y' = y*cos(x), y(a) = exp(sin(a)).
Usage: cargo run --bin ode -- a b h [output-directory]
Requires finite a < b, h > 0, and (b-a)/h to be an integer >= 2.
Writes five CSV tables on the grid h; Runge orders use h, h/3, h/9.
Default output directory: data/ode. Undefined orders are written as n/a.";

fn write_table(path: &Path, rows: &[Row]) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    writeln!(file, "j;xⱼ;yₑₓ;δⱼ;pⱼ")?;
    for row in rows {
        write!(
            file,
            "{};{:.17e};{:.17e};{:.17e};",
            row.j, row.x, row.exact, row.error
        )?;
        match row.order {
            Some(order) => writeln!(file, "{order:.17e}")?,
            None => writeln!(file, "n/a")?,
        }
    }
    file.flush()
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || args == ["--help"] || args == ["-h"] {
        println!("{USAGE}");
        return Ok(());
    }
    if !(3..=4).contains(&args.len()) {
        return Err(USAGE.into());
    }
    let parse = |i: usize, name: &str| {
        args[i]
            .parse::<f64>()
            .map_err(|_| format!("Invalid {name}: {}", args[i]))
    };

    let a = parse(0, "a")?;
    let b = parse(1, "b")?;
    let h = parse(2, "h")?;

    let grid = Grid::new(a, b, h)?;

    let directory = args
        .get(3)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("data/ode"));

    let tables = Method::METHODS
        .into_iter()
        .map(|method| {
            analyze(&grid, method)
                .map(|rows| (method, rows))
                .map_err(|err| format!("{}: {err}", method.name()))
        })
        .collect::<Result<Vec<_>, _>>()?;

    fs::create_dir_all(&directory).map_err(|err| format!("{}: {err}", directory.display()))?;

    println!(
        "[GRID]\n  a = {}, b = {}, h = {}, N = {}",
        grid.xⱼ(0),
        grid.xⱼ(grid.intervals()),
        grid.step(),
        grid.intervals()
    );

    for (method, rows) in tables {
        let path = directory.join(format!("{}.csv", method.file_stem()));
        write_table(&path, &rows).map_err(|err| format!("{}: {err}", path.display()))?;

        let max_error = rows.iter().map(|row| row.error).fold(0., f64::max);
        let last_order = rows
            .last()
            .and_then(|row| row.order)
            .map(|p| format!("{p:.6}"))
            .unwrap_or_else(|| "n/a".into());

        println!(
            "[METHOD: {}]\n  max error = {max_error:.6e},\n  p(b) = {last_order}\n  out -> {}",
            method.name(),
            path.display()
        );
    }
    Ok(())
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
