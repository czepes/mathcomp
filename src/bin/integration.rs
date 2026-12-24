use std::{
    env,
    io::{self, Write},
};

use mathcomp::integration::*;

fn read_n() -> usize {
    if let Some(arg) = env::args().nth(1) {
        return arg.trim().parse().unwrap_or_else(|_| {
            eprintln!("N must be a natural number; received = {arg}");
            std::process::exit(1)
        });
    }

    print!("Enter N (number of elementary segments): ");
    io::stdout().flush().ok();
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("Failed to read input");
    line.trim().parse().unwrap_or_else(|_| {
        eprintln!("N must be a natural number");
        std::process::exit(1)
    })
}

pub fn f1(x: f64) -> f64 {
    x.exp() * x.cos()
}

pub fn precise1() -> f64 {
    let prim = |x: f64| x.exp() * (x.cos() + x.sin()) / 2.;
    prim(7.) - prim(5.)
}

pub fn f2(x: f64) -> f64 {
    (1. + x).ln() / x
}

pub fn precise2() -> f64 {
    let pi = std::f64::consts::PI;
    let li2: f64 = (1..=60)
        .map(|k| {
            let k = k as f64;
            (-1.0f64 / 3.).powf(k) / (k * k)
        })
        .sum();
    pi * pi / 12. + 0.5 * 3.0f64.ln().powi(2) + li2
}

fn main() {
    let methods = Method::METHODS;

    let n = read_n();
    if n == 0 {
        eprintln!("N must be positive");
        std::process::exit(1);
    }

    let integrals = [
        Integral {
            title: "∫₅⁷ eˣcos(x) dx",
            f: f1,
            a: 5.,
            b: 7.,
            precise: precise1(),
        },
        Integral {
            title: "∫₁³ ln(1+x)/x dx",
            f: f2,
            a: 1.,
            b: 3.,
            precise: precise2(),
        },
    ];

    println!("[##]  N = {n}");
    for (int, i) in integrals.iter().zip(1..) {
        let Integral {
            title,
            f,
            a,
            b,
            precise,
        } = *int;

        println!("[{:02}]  I = {} = {:.12}", i, title, precise);
        println!(
            "|  |  {:<22} {:>20} {:>14} {:>12}",
            "Method", "S", "|S - I|", "k"
        );

        let mut values = Vec::new();

        for method in methods {
            let s = method.calc(f, a, b, n);
            values.push(s);
            let k = match runge_order(method.func(), f, a, b, n) {
                Some(k) => format!("{k:.3}"),
                None => "n/a".to_string(),
            };

            println!(
                "|  |  {:<22} {:>20} {:>14.3e} {:>12}",
                method.name(),
                s,
                (s - precise).abs(),
                k
            );
        }

        println!("[==]  Method differences:");
        for i in 0..methods.len() {
            for j in (i + 1)..methods.len() {
                println!(
                    "|  |  |{:<20} - {:>20}| = {:.3e}",
                    methods[i].name(),
                    methods[j].name(),
                    (values[i] - values[j]).abs()
                );
            }
        }
    }
    println!("[##]  FIN");
}
