#![allow(mixed_script_confusables, confusable_idents)]

use mathcomp::slae::{LinearSystem, method};
use std::{env, fs, io, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Solve SLAE using Jacobi and Gauss-Seidel iterative methods");
        println!("Usage: {} path/to/slae.txt [...]", args[0]);
        return;
    }

    for inpath in args.iter().skip(1) {
        let system = match LinearSystem::load(inpath) {
            Ok(system) => system,
            Err(err) => {
                eprintln!("Failed to load SLAE from {inpath}: {err}");
                process::exit(1);
            }
        };

        let mut outpath = String::from(inpath);
        outpath.push_str(".res");
        let mut outfile = match fs::File::create(&outpath) {
            Ok(file) => file,
            Err(err) => {
                eprintln!("Failed to open file {outpath}: {err}");
                process::exit(1);
            }
        };
        let mut stdout = io::stdout();

        println!("[ ===== File : {inpath} ===== ]");
        match system.write(&mut stdout) {
            Ok(_) => {}
            Err(err) => {
                eprintln!("Failed to print system: {err}");
                process::exit(1);
            }
        }
        match system.write(&mut outfile) {
            Ok(_) => {}
            Err(err) => {
                eprintln!("Failed to write system to {outpath}: {err}");
                process::exit(1);
            }
        }

        if system.a.has_zero_diagonal() {
            eprintln!(
                "[Fail] Iterative methods are not applicable: matrix A has zeros on diagonal"
            );
            process::exit(1);
        }

        let εs = [1e-4, 1e-6];
        for ε in εs {
            for variant in method::Iterative::iter() {
                let result = match system.solve(ε, variant.method()) {
                    Ok(result) => result,
                    Err(err) => {
                        eprintln!("{err}");
                        continue;
                    }
                };

                match result.write(*variant, &mut outfile) {
                    Ok(_) => {}
                    Err(err) => {
                        eprintln!("Failed to write results to {outpath}: {err}");
                        process::exit(1);
                    }
                };

                match result.write(*variant, &mut stdout) {
                    Ok(_) => {}
                    Err(err) => {
                        eprintln!("Failed to print results: {err}");
                        process::exit(1);
                    }
                };
            }
        }

        println!("[Done] Results are saved to {outpath}");
    }
}
