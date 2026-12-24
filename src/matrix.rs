use core::fmt;
use std::{
    fs,
    io::{self, BufRead},
    ops,
};

pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: Vec::new(),
        }
    }

    pub fn from_vec(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        let size = data.len();
        assert_eq!(
            size,
            rows * cols,
            "Invalid data size: {size} != {rows} * {cols}"
        );
        Self { rows, cols, data }
    }

    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.; rows * cols],
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<f64> {
        if row < self.rows && col < self.cols {
            Some(self[(row, col)])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut f64> {
        if row < self.rows && col < self.cols {
            Some(&mut self.data[row * self.cols + col])
        } else {
            None
        }
    }

    pub fn set(&mut self, row: usize, col: usize, value: f64) -> Result<(), String> {
        if row < self.rows && col < self.cols {
            self.data[row * self.cols + col] = value;
            Ok(())
        } else {
            Err(format!("Index ({row}, {col}) is out of matrix bounds"))
        }
    }

    pub fn mul_vec(&self, vec: &[f64]) -> Vec<f64> {
        let len = vec.len();
        assert_eq!(
            self.cols, len,
            "Invalid matrix and vector sizes: {} != {len}",
            self.cols,
        );

        let mut res = vec![0.; self.rows];
        for (r, row) in res.iter_mut().zip(0..) {
            for (v, col) in vec.iter().zip(0..) {
                *r += self.data[row * self.cols + col] * v;
            }
        }

        res
    }

    pub fn is_diagonal(&self) -> bool {
        for row in 0..self.rows {
            let d = self.data[row * self.cols + row].abs();
            let mut rest = 0.;

            for col in 0..self.cols {
                if row == col {
                    continue;
                }
                rest += self.data[row * self.cols + col].abs();
            }

            if d <= rest {
                return false;
            }
        }

        true
    }

    pub fn has_zero_diagonal(&self) -> bool {
        (0..self.rows).any(|r| self.data[r * self.cols + r] == 0.)
    }

    pub fn save(&self, path: &str) -> io::Result<()> {
        let mut file = fs::File::create(path)?;
        self.write(&mut file)
    }

    pub fn load(path: &str) -> io::Result<Self> {
        let file = fs::File::open(path)?;
        Self::read(&file)
    }

    pub fn write(&self, out: &mut impl io::Write) -> io::Result<()> {
        writeln!(out, "{} {}", self.rows, self.cols)?;

        let len = self
            .data
            .iter()
            .filter(|v| !v.is_nan())
            .map(|v| v.to_string().len())
            .max()
            .unwrap_or(0);

        for r in 0..self.rows {
            let mut line = String::new();
            for c in 0..self.cols {
                line.push_str(&format!("{:len$} ", self.data[r * self.cols + c]));
            }
            line.pop();
            writeln!(out, "{}", line)?;
        }

        Ok(())
    }

    pub fn read(file: &fs::File) -> io::Result<Self> {
        let reader = io::BufReader::new(file);

        let mut data = Vec::new();
        let mut rows = 0;
        let mut cols = 0;

        for line in reader.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }

            let mut row_cols = 0;
            for val in line.split_whitespace() {
                let val: f64 = val
                    .parse()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                data.push(val);
                row_cols += 1;
            }

            if cols == 0 {
                cols = row_cols;
            } else if cols != row_cols {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Inconsistent row lengths",
                ));
            }
            rows += 1;
        }

        Ok(Self { rows, cols, data })
    }
}

impl ops::Index<(usize, usize)> for Matrix {
    type Output = f64;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        assert!(
            row < self.rows && col < self.cols,
            "Index ({row}, {col}) is out of matrix bounds"
        );
        &self.data[row * self.cols + col]
    }
}

impl ops::IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        assert!(
            row < self.rows && col < self.cols,
            "Index out of matrix bounds"
        );
        &mut self.data[row * self.cols + col]
    }
}

// impl ops::Index<usize> for Matrix {
//     type Output = [f64];
//
//     fn index(&self, row: usize) -> &Self::Output {
//         assert!(row < self.rows, "Row {row} is out of matrix bounds");
//         let start = row * self.cols;
//         let end = start + self.cols;
//         &self.data[start..end]
//     }
// }
//
// impl ops::IndexMut<usize> for Matrix {
//     fn index_mut(&mut self, row: usize) -> &mut Self::Output {
//         assert!(row < self.rows, "Row {row} is out of matrix bounds");
//         let start = row * self.cols;
//         let end = start + self.cols;
//         &mut self.data[start..end]
//     }
// }

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for r in 0..self.rows {
            let mut line = String::new();
            for c in 0..self.cols {
                line.push_str(&format!("{} ", self[(r, c)]));
            }
            line.pop();
            writeln!(f, "{}", line)?;
        }
        Ok(())
    }
}
