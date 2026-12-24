#![allow(mixed_script_confusables, uncommon_codepoints)]

use mathcomp::equations::{CubicEquation, input, iterative::Iterations};
use std::{env, path::Path};

const DEL: &str = "[    ]";
const GAP: &str = "      ";

fn tf(b: bool) -> &'static str {
    if b { "O" } else { "X" }
}

fn print_table(name: &str, iters: &Iterations, equation: &CubicEquation, z: f64, ε: f64) {
    println!(
        "{DEL} {name} : {} iterations ; root = {:.12} (ε = {ε:e})",
        iters.steps(),
        iters.root()
    );
    println!(
        "{GAP} | {:>2} | {:>16} | {:>11} | {:>9} {:>3} | {:>9} {:>3} | {:>9} {:>3} | {:3}",
        "n", "xₙ", "f(xₙ)", "δxₙ", "< ε", "δₙ", "< ε", "|f(xₙ)|", "< ε", "δₙ < δₙ₋₁²"
    );

    let mut δₚ = None;

    for n in 0..=iters.steps() {
        let xₙ = iters.xs[n];
        let fxₙ = equation.f(xₙ);
        let δₙ = (xₙ - z).abs();
        let δxₙ = if n > 0 {
            let xₚ = iters.xs[n - 1];
            Some((xₚ - xₙ).abs())
        } else {
            None
        };

        println!(
            "{GAP} | {n:>2} | {xₙ:>16.12} | {fxₙ:>11.3e} | {:>9} {:>3} | {:>9.2e} {:>3} | {:>9.2e} {:>3} | {:3}",
            match δxₙ {
                Some(δxₙ) => format!("{:.2e}", δxₙ),
                None => String::from("-"),
            },
            match δxₙ {
                Some(δxₙ) => tf(δxₙ < ε),
                None => "-",
            },
            δₙ,
            tf(δₙ < ε),
            fxₙ.abs(),
            tf(fxₙ.abs() < ε),
            match δₚ {
                Some(δₚ) => tf(δₙ < (δₚ * δₚ)),
                None => "-",
            }
        );

        δₚ = Some(δₙ);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Find roots of cubic equations of form x³ + ax² + bx + c = 0");
        println!("with Bisection, Newton, Newton Simple and Secant methods.");
        println!("Compare effectiveness of whose methods.");
        println!("\nUsage: {} path/to/file.csv", args[0]);
        println!("\nInput file must be a .csv table with columns: a;b;c;l;r;εz;ε;");
        println!("where a, b, c - equation coefficients");
        println!("      l, r    - range [l; r] boundaries");
        println!("      εz, ε   - precisions for precise and iterative solutions");
        return;
    }

    let infile = &args[1];
    let path = Path::new(infile);

    let lines = match input::read_input(path) {
        Ok(lines) => lines,
        Err(err) => {
            eprintln!("Failed to read {infile}: {err}");
            return;
        }
    };

    for (i, line) in (1..).zip(lines) {
        let equation = CubicEquation::from(&line);
        println!("[{i:4}] {:=>98}", "");
        println!("{GAP} Equation     : {equation}");

        let range = match line.range {
            Some(range) => range,
            None => {
                eprintln!("{GAP} Range [l; r] is missing.");
                continue;
            }
        };

        let εs = line.εs;
        if εs.len() < 2 {
            eprintln!("{GAP} εz for precise solution, ε for iterative solutions are missing.");
            continue;
        }
        let (εz, ε) = (εs[0], εs[1]);

        // Bisection precise root
        let z = equation.bisect(range, εz);
        println!("{GAP} z = {} (ε = {εz:e})", z.value);
        println!("{GAP} f(z) = {:e}", equation.f(z.value));

        // Besection
        let root = equation.bisect(range, ε);
        println!(
            "{DEL} Bisection : {} iterations ; root = {:12} (ε = {ε:e})",
            root.steps, root.value
        );

        // Iterative methods
        let mut results = Vec::new();
        let x0 = equation.theorem(range.0, range.1).unwrap_or_else(|err| {
            eprintln!("Theorem failure: {err}");
            std::process::exit(1);
        });
        let mut x1 = if x0 == range.0 { range.1 } else { range.0 };

        match equation.newton(x0, ε) {
            Ok(iters) => {
                print_table("Newton", &iters, &equation, z.value, ε);
                if x1 == range.1 {
                    x1 = iters.xs[1];
                }
                results.push(("Newton", iters));
            }
            Err(err) => eprintln!("Failed to solve with Newton: {err}"),
        }

        match equation.newton_simple(x0, ε) {
            Ok(iters) => {
                print_table("Newton Simple", &iters, &equation, z.value, ε);
                if x1 == range.1 {
                    x1 = iters.xs[1];
                }
                results.push(("Newton Simple", iters));
            }
            Err(err) => eprintln!("Failed to solve with Newton: {err}"),
        }

        match equation.secant(x0, x1, ε) {
            Ok(iters) => {
                print_table("Secant", &iters, &equation, z.value, ε);
                results.push(("Secant", iters));
            }
            Err(err) => eprintln!("Failed to solve with Newton: {err}"),
        }

        // Summary
        println!("{DEL} Summary");
        println!("{GAP} Iterations until |xₙ - z| < ε:");
        println!("{GAP} {name:13} : {}", root.steps, name = "Bisection");
        for (name, iters) in &results {
            println!("{GAP} {name:13} : {}", iters.steps());
        }
    }
    println!("[ENDE] {:=>98}", "");
}
