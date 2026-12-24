#![allow(mixed_script_confusables, confusable_idents, uncommon_codepoints)]

use mathcomp::ode::{Grid, Method, StartMethod, analyze, exact, solve};

#[test]
fn grid_preserves_the_requested_step_and_endpoints() {
    let grid = Grid::new(-0.3, 0.7, 0.1).unwrap();
    assert_eq!(grid.intervals(), 10);
    assert_eq!(grid.step(), 0.1);
    assert_eq!(grid.xⱼ(0), -0.3);
    assert!((grid.xⱼ(10) - 0.7).abs() < 1e-15);
}

#[test]
fn invalid_grids_are_rejected() {
    for (a, b, h) in [
        (0., 1., 0.),
        (0., 1., -0.1),
        (1., 0., 0.1),
        (0., 0., 0.1),
        (0., 1., 0.3),
        (0., 1., 1.),
        (f64::NAN, 1., 0.1),
        (0., f64::INFINITY, 0.1),
        (0., 1., f64::NAN),
        (0., 1., f64::INFINITY),
        (1e16, 1e16 + 100., 1.),
        (0., 1., 1e-30),
    ] {
        assert!(Grid::new(a, b, h).is_err(), "a={a}, b={b}, h={h}");
    }
}

#[test]
fn every_method_uses_the_exact_initial_condition() {
    let grid = Grid::new(0.2, 1.2, 0.1).unwrap();
    for method in Method::METHODS {
        let y = solve(&grid, method).unwrap();
        assert_eq!(y.len(), 11);
        assert_eq!(y[0], exact(0.2));
        assert!(y.iter().all(|y| y.is_finite()));
    }
}

#[test]
fn one_step_schemes_satisfy_their_difference_equations() {
    let grid = Grid::new(0.2, 1.2, 0.1).unwrap();
    let h = grid.step();
    for method in [Method::Euler, Method::Symmetric] {
        let y = solve(&grid, method).unwrap();
        for j in 0..grid.intervals() {
            let f0 = grid.xⱼ(j).cos() * y[j];
            let f1 = grid.xⱼ(j + 1).cos() * y[j + 1];
            let rhs = if method == Method::Euler {
                f0
            } else {
                (f0 + f1) / 2.
            };
            assert!(((y[j + 1] - y[j]) / h - rhs).abs() < 1e-13);
        }
    }
}

#[test]
fn compact_schemes_satisfy_simpsons_identity_and_the_start_equation() {
    let grid = Grid::new(-0.4, 0.6, 0.1).unwrap();
    let h = grid.step();
    for start in [
        StartMethod::Euler,
        StartMethod::Symmetric,
        StartMethod::Compact3,
    ] {
        let y = solve(&grid, Method::Compact4(start)).unwrap();
        let f = |j: usize| grid.xⱼ(j).cos() * y[j];
        for j in 1..grid.intervals() {
            let residual =
                (y[j + 1] - y[j - 1]) / (2. * h) - (f(j - 1) + 4. * f(j) + f(j + 1)) / 6.;
            assert!(residual.abs() < 1e-13, "{start:?}: {residual}");
        }
        let rhs = match start {
            StartMethod::Euler => f(0),
            StartMethod::Symmetric => (f(0) + f(1)) / 2.,
            StartMethod::Compact3 => (5. * f(0) + 8. * f(1) - f(2)) / 12.,
        };
        assert!(((y[1] - y[0]) / h - rhs).abs() < 1e-13);
    }
}

#[test]
fn compact3_start_matches_the_explicit_formula_for_a_variable_coefficient() {
    for (a, h) in [(-0.4, 0.1), (0., 0.05), (0.2, 0.02), (1.1, 0.2)] {
        let grid = Grid::new(a, a + 2. * h, h).unwrap();
        let y = solve(&grid, Method::Compact4(StartMethod::Compact3)).unwrap();
        let c0 = grid.xⱼ(0).cos();
        let c1 = grid.xⱼ(1).cos();
        let c2 = grid.xⱼ(2).cos();
        let expected = (12. + 5. * h * (c0 - c2) - 2. * h * h * c0 * c2)
            / (12. - 4. * h * (2. * c1 + c2) + 4. * h * h * c1 * c2)
            * y[0];
        assert!((y[1] - expected).abs() < 8. * f64::EPSILON * expected.abs());
    }
}

#[test]
fn runge_orders_match_the_expected_global_orders_at_shared_nodes() {
    let grid = Grid::new(0.2, 0.8, 0.02).unwrap();
    let expected = [1., 2., 2., 3., 4.];
    for (method, expected) in Method::METHODS.into_iter().zip(expected) {
        let rows = analyze(&grid, method).unwrap();
        assert_eq!(rows.len(), grid.intervals() + 1);
        assert_eq!(rows[0].error, 0.);
        assert_eq!(rows[0].order, None);
        let coarse = solve(&grid, method).unwrap();
        let medium = solve(&Grid::new(0.2, 0.8, grid.step() / 3.).unwrap(), method).unwrap();
        let fine = solve(&Grid::new(0.2, 0.8, grid.step() / 9.).unwrap(), method).unwrap();
        for j in [10, 29, 30] {
            let row = &rows[j];
            assert_eq!(row.j, j);
            assert_eq!(row.x, grid.xⱼ(j));
            assert_eq!(row.exact, exact(row.x));
            assert_eq!(row.error, (row.exact - coarse[j]).abs());
            let order = row.order.unwrap();
            let direct = ((medium[3 * j] - fine[9 * j]).abs() / (coarse[j] - medium[3 * j]).abs())
                .log(1. / 3.);
            assert!((order - direct).abs() < 1e-12);
            assert!(
                (order - expected).abs() < 0.16,
                "{method:?}, j={j}: p={order}"
            );
        }
    }
}

#[test]
fn refinement_reduces_the_maximum_error_for_every_method() {
    for method in Method::METHODS {
        let max_error = |h| {
            analyze(&Grid::new(0.2, 1.2, h).unwrap(), method)
                .unwrap()
                .iter()
                .map(|row| row.error)
                .fold(0., f64::max)
        };
        assert!(max_error(0.05) < max_error(0.1), "{method:?}");
    }
}

#[test]
fn a_zero_cancels_the_leading_error_of_the_symmetric_start() {
    let grid = Grid::new(0., 1., 0.025).unwrap();
    let rows = analyze(&grid, Method::Compact4(StartMethod::Symmetric)).unwrap();
    for j in [20, 39, 40] {
        assert!((rows[j].order.unwrap() - 4.).abs() < 0.05);
    }
}

#[test]
fn overflow_of_the_numerical_solution_is_reported() {
    let grid = Grid::new(0., 10000., 10.).unwrap();
    let error = solve(&grid, Method::Euler).unwrap_err();
    assert!(error.contains("Non-finite"));
}

#[test]
fn a_two_interval_grid_is_sufficient_for_all_methods() {
    let grid = Grid::new(0.2, 0.4, 0.1).unwrap();
    for method in Method::METHODS {
        let rows = analyze(&grid, method).unwrap();
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|row| row.error.is_finite()));
    }
}

#[test]
fn singular_compact_step_is_reported() {
    let grid = Grid::new(-6., 0., 3.).unwrap();
    for start in [
        StartMethod::Euler,
        StartMethod::Symmetric,
        StartMethod::Compact3,
    ] {
        assert!(solve(&grid, Method::Compact4(start)).is_err());
    }
}

#[test]
fn singular_symmetric_step_is_reported() {
    let a = -2.;
    let h = 2.;
    let grid = Grid::new(a, a + 2. * h, h).unwrap();
    assert!(solve(&grid, Method::Symmetric).is_err());
    assert!(solve(&grid, Method::Compact4(StartMethod::Symmetric)).is_err());
}
