use std::{
    fs,
    io::{self, BufRead},
};

pub mod method;

use crate::matrix::Matrix;
use crate::slae::method::*;

pub fn chebyshev_norm(v: &[f64]) -> Option<f64> {
    v.iter().map(|v| v.abs()).max_by(|a, b| a.total_cmp(b))
}

pub fn does_converge(v: &[f64], ε: f64) -> bool {
    match chebyshev_norm(v) {
        Some(norm) => norm < ε,
        None => false,
    }
}

// A * x = f
pub struct LinearSystem {
    pub a: Matrix,
    pub f: Vec<f64>,
    pub x: Vec<f64>,
}

impl LinearSystem {
    pub fn save(&self, path: &str) -> io::Result<()> {
        let mut file = fs::File::create(path)?;
        self.write(&mut file)
    }

    pub fn write(&self, out: &mut impl io::Write) -> io::Result<()> {
        writeln!(out, "[Matrix A]")?;
        self.a.write(out)?;

        writeln!(out, "[Vector f]")?;
        let f: Vec<String> = self.f.iter().map(|v| v.to_string()).collect();
        writeln!(out, "{}", f.join(" "))?;

        writeln!(out, "[Vector x]")?;
        let x: Vec<String> = self.x.iter().map(|v| v.to_string()).collect();
        writeln!(out, "{}", x.join(" "))?;

        Ok(())
    }

    pub fn load(path: &str) -> io::Result<Self> {
        let file = fs::File::open(path)?;
        Self::read(&file)
    }

    pub fn read(file: &fs::File) -> io::Result<Self> {
        let reader = io::BufReader::new(file);

        let mut section = String::new();
        let mut rows = 0;
        let mut cols = 0;
        let mut data = Vec::new();
        let mut f = Vec::new();
        let mut x = Vec::new();

        for line in reader.lines() {
            let line = line?.trim().to_string();
            if line.is_empty() {
                continue;
            }

            if line.starts_with("[") && line.ends_with("]") {
                section = line.to_string();
                continue;
            }

            match &section[..] {
                "[Matrix A]" => {
                    if rows == 0 && cols == 0 {
                        let sizes: Vec<usize> = line
                            .split_whitespace()
                            .map(|s| s.parse().expect("Failed to parse matrix sizes"))
                            .collect();
                        rows = sizes[0];
                        cols = sizes[1];
                    } else {
                        for num in line.split_whitespace() {
                            let val: f64 = num
                                .parse()
                                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                            data.push(val);
                        }
                    }
                }
                "[Vector f]" => {
                    for num in line.split_whitespace() {
                        let val: f64 = num
                            .parse()
                            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                        f.push(val);
                    }
                }
                "[Vector x]" => {
                    for num in line.split_whitespace() {
                        let val: f64 = num
                            .parse()
                            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                        x.push(val);
                    }
                }
                _ => {}
            }
        }

        let a = Matrix::from_vec(rows, cols, data);
        let mut system = LinearSystem { a, f, x };

        assert_eq!(
            system.a.cols,
            system.x.len(),
            "Inconsistent sizes of matrix A and vector x"
        );

        if system.f.is_empty() {
            system.f();
        }

        Ok(system)
    }

    pub fn f(&mut self) {
        let f = self.a.mul_vec(&self.x);
        self.f = f;
    }

    pub fn jacobi(&self, ε: f64) -> Result<IterResult, String> {
        if self.a.has_zero_diagonal() {
            return Err(String::from(
                "Jacobi is not applicable: matrix A has zeros on diagonal",
            ));
        }

        let n = self.a.cols;
        let mut xk = vec![0.; n * 2];
        let mut zk: Vec<f64> = vec![0.; n];
        let mut rk: Vec<f64> = vec![0.; n];

        let mut err = None;
        let mut res = None;

        for k in 1..Iterative::MAX_ITERATIONS {
            let kp = (k - 1) % 2;
            let kc = kp ^ 1;
            let start = kc * n;
            let end = start + n;

            for i in 0..n {
                // SUM = Σ{j != i} (aᵢⱼxᵏ¹ⱼ) : k1 = k - 1
                let mut sum = 0.;
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    sum += self.a[(i, j)] * xk[kp * n + j];
                }

                // xᵏᵢ =  (fᵢ - SUM) / aᵢᵢ
                xk[kc * n + i] = (self.f[i] - sum) / self.a[(i, i)];
            }

            let ax = self.a.mul_vec(&xk[start..end]);
            for i in 0..n {
                // zᵏ = xᵏ - x
                zk[i] = xk[kc * n + i] - self.x[i];

                // rᵏ = Axᵏ - f
                rk[i] = ax[i] - self.f[i];
            }

            if err.is_none() && does_converge(&zk, ε) {
                err = Some(k);
            };

            if res.is_none() && does_converge(&rk, ε) {
                res = Some(k);
            }

            if err.is_some() && res.is_some() {
                let xk = Vec::from(&xk[start..end]);
                return Ok(IterResult {
                    ε,
                    err,
                    res,
                    x: Some(xk),
                });
            }
        }

        Ok(IterResult {
            ε,
            err,
            res,
            x: None,
        })
    }

    pub fn seidel(&self, ε: f64) -> Result<IterResult, String> {
        if self.a.has_zero_diagonal() {
            return Err(String::from(
                "Seidel is not applicable: matrix A has zeros on diagonal",
            ));
        }

        let n = self.a.cols;
        let mut xk = vec![0.; n * 2];
        let mut zk: Vec<f64> = vec![0.; n];
        let mut rk: Vec<f64> = vec![0.; n];

        let mut err = None;
        let mut res = None;

        for k in 1..Iterative::MAX_ITERATIONS {
            let kp = (k - 1) % 2;
            let kc = kp ^ 1;
            let start = kc * n;
            let end = start + n;

            for i in 0..n {
                // SUM_L = Σ{j \in 0..=(i-1)} (aᵢⱼxᵏⱼ)
                let mut suml = 0.;
                for j in 0..i {
                    suml += self.a[(i, j)] * xk[kc * n + j];
                }

                // SUM_R = Σ{j \in (i+1..n} (aᵢⱼxᵏ¹ⱼ) : k1 = k - 1
                let mut sumr = 0.;
                for j in (i + 1)..n {
                    sumr += self.a[(i, j)] * xk[kp * n + j];
                }

                // xᵏᵢ =  (fᵢ - SUM_L - SUM_R) / aᵢᵢ
                xk[kc * n + i] = (self.f[i] - suml - sumr) / self.a[(i, i)];
            }

            let ax = self.a.mul_vec(&xk[start..end]);
            for i in 0..n {
                // zᵏ = xᵏ - x
                zk[i] = xk[kc * n + i] - self.x[i];

                // rᵏ = Axᵏ - f
                rk[i] = ax[i] - self.f[i];
            }

            if err.is_none() && does_converge(&zk, ε) {
                err = Some(k);
            };

            if res.is_none() && does_converge(&rk, ε) {
                res = Some(k);
            }

            if err.is_some() && res.is_some() {
                let xk = Vec::from(&xk[start..end]);
                return Ok(IterResult {
                    ε,
                    err,
                    res,
                    x: Some(xk),
                });
            }
        }

        Ok(IterResult {
            ε,
            err,
            res,
            x: None,
        })
    }

    pub fn solve(&self, ε: f64, method: Method) -> Result<IterResult, String> {
        match method {
            Method::Iterative(variant) => match variant {
                Iterative::Jacobi => self.jacobi(ε),
                Iterative::GaussSeidel => self.seidel(ε),
            },
        }
    }
}
