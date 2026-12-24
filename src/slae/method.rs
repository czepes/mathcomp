use std::{io, slice};

#[derive(Clone, Copy)]
pub enum Method {
    Iterative(Iterative),
}

#[derive(Clone, Copy)]
pub enum Iterative {
    Jacobi,
    GaussSeidel,
}
impl Iterative {
    pub const MAX_ITERATIONS: usize = 100_000;
    const VARIANTS: [Self; 2] = [Self::Jacobi, Self::GaussSeidel];

    pub fn iter() -> slice::Iter<'static, Self> {
        Self::VARIANTS.iter()
    }

    pub fn method(&self) -> Method {
        Method::Iterative(*self)
    }
}

pub struct IterResult {
    pub ε: f64,
    pub err: Option<usize>,
    pub res: Option<usize>,
    pub x: Option<Vec<f64>>,
}
impl IterResult {
    pub fn write(&self, variant: Iterative, file: &mut impl io::Write) -> io::Result<()> {
        writeln!(
            file,
            "[{} : ε = {:e}]",
            match variant {
                Iterative::Jacobi => "Jacobi",
                Iterative::GaussSeidel => "Seidel",
            },
            self.ε
        )?;
        match self.res {
            Some(steps) => writeln!(file, "| Converges on the residual in {steps} steps")?,
            None => writeln!(file, "| Doesn't converge on the residual")?,
        };
        match self.err {
            Some(steps) => writeln!(file, "| Converges on the error in {steps} steps")?,
            None => writeln!(file, "| Doesn't converge on the error")?,
        };
        Ok(())
    }
}
