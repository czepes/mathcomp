use mathcomp::spline::*;

fn nodes() -> (Vec<f64>, Vec<f64>) {
    let x = random_grid(-3., 4., 9, 7);
    let y = x.iter().map(|x| x * x.sin()).collect();
    (x, y)
}

#[test]
fn interpolates_nodes() {
    let (x, y) = nodes();
    let s = CubicSpline::natural(&x, &y).unwrap();
    for (xi, yi) in x.iter().zip(&y) {
        assert!((s.eval(*xi) - yi).abs() < 1e-12);
    }
}

#[test]
fn natural_boundary_conditions() {
    let (x, y) = nodes();
    let s = CubicSpline::natural(&x, &y).unwrap();
    assert!(s.second_derivative(x[0]).abs() < 1e-12);
    assert!(s.second_derivative(*x.last().unwrap()).abs() < 1e-12);
}

#[test]
fn c2_continuity_at_interior_nodes() {
    let (x, y) = nodes();
    let s = CubicSpline::natural(&x, &y).unwrap();
    let eps = 1e-9;
    for &xi in &x[1..x.len() - 1] {
        assert!((s.eval(xi - eps) - s.eval(xi + eps)).abs() < 1e-7);
        assert!((s.derivative(xi - eps) - s.derivative(xi + eps)).abs() < 1e-7);
        assert!((s.second_derivative(xi - eps) - s.second_derivative(xi + eps)).abs() < 1e-7);
    }
}

#[test]
fn reproduces_linear_function() {
    let x = uniform_grid(0., 5., 5);
    let y: Vec<f64> = x.iter().map(|x| 2. * x + 1.).collect();
    let s = CubicSpline::natural(&x, &y).unwrap();
    for t in [0.3, 1.7, 4.9] {
        assert!((s.eval(t) - (2. * t + 1.)).abs() < 1e-12);
    }
}

#[test]
fn general_boundary_second_derivatives() {
    // y = x³ на [0, 2]: S″(0) = 0, S″(2) = 12 воспроизводит куб точно
    let x = uniform_grid(0., 2., 4);
    let y: Vec<f64> = x.iter().map(|x| x.powi(3)).collect();
    let s = CubicSpline::new(&x, &y, 0., 12.).unwrap();
    for t in [0.2, 0.9, 1.6] {
        assert!((s.eval(t) - t.powi(3)).abs() < 1e-12);
    }
}

#[test]
fn two_nodes_give_a_line() {
    let s = CubicSpline::natural(&[0., 2.], &[1., 5.]).unwrap();
    assert!((s.eval(1.) - 3.).abs() < 1e-12);
}

#[test]
fn rejects_bad_input() {
    assert!(CubicSpline::natural(&[0., 1., 1.], &[0., 1., 2.]).is_err());
    assert!(CubicSpline::natural(&[0.], &[0.]).is_err());
    assert!(CubicSpline::natural(&[0., 1.], &[0.]).is_err());
}

#[test]
fn grids_are_valid() {
    let g = random_grid(-1., 3., 12, 42);
    assert_eq!(g.len(), 13);
    assert_eq!((g[0], g[12]), (-1., 3.));
    assert!(g.windows(2).all(|w| w[1] > w[0]));
    assert_eq!(uniform_grid(0., 1., 4), vec![0., 0.25, 0.5, 0.75, 1.]);
}
