use mathcomp::tridiagonal::{TridiagData, input, tridiag_algorithm};
use std::{env, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Solve SLAE using tridiagonal matrix algorithm");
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
        let data = TridiagData::from(&line);

        println!("[{i:02}] {:=>50}", "");
        println!("{data}");

        match tridiag_algorithm(&data) {
            Ok(result) => {
                for (j, x) in (1..).zip(result) {
                    println!("x[{j}] = {x:.8}");
                }
            }
            Err(err) => {
                eprintln!("Failed to apply tridiagonal algorithm: {err}");
            }
        }
    }
    println!("[FI] {:=>50}", "");
}
