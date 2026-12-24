#![allow(mixed_script_confusables)]

use mathcomp::equations::{CubicEquation, input};
use std::{env, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Find roots of cubic equation of form x³ + ax² + bx + c = 0");
        println!("Usage: {} path/to/file.csv", args[0]);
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
        const GAP: &str = "      ";
        let equation = CubicEquation::from(&line);

        println!("[{i:4}] {:=>50}", "");
        println!("{GAP} {equation}:");

        for (j, ε) in (1..).zip(line.εs) {
            let roots = equation.solve_bisect(ε);

            println!("[{i:2}.{j}] ε = {ε}:");
            for (k, root) in (1..).zip(roots) {
                println!("{GAP} root {k} = {root}");
            }
        }
    }
    println!("[ENDE] {:=>50}", "");
}
