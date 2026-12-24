use mathcomp::transport::{BOUNDARY_TOLERANCE, Grid, Profile, X_MAX, X_MIN, solve};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn grid_preserves_the_domain_and_time_parameters() {
    let grid = Grid::new(0.1, 0.8, 2., 2.).unwrap();
    assert_eq!(grid.intervals(), 350);
    assert_eq!(grid.step(), 0.1);
    assert_eq!(grid.courant(), 0.8);
    assert_eq!(grid.final_time(), 2.);
    assert_eq!(grid.speed(), 2.);
    close(grid.time_step(), 0.04, 1e-16);
    assert_eq!(grid.x(0), X_MIN);
    assert_eq!(grid.x(grid.intervals()), X_MAX);
}

#[test]
fn invalid_parameters_are_rejected() {
    for (h, r, time, speed) in [
        (0., 0.5, 1., 1.),
        (-0.1, 0.5, 1., 1.),
        (0.3, 0.5, 1., 1.),
        (35., 0.5, 1., 1.),
        (0.1, 0., 1., 1.),
        (0.1, -0.5, 1., 1.),
        (0.1, 0.5, -1., 1.),
        (0.1, 0.5, 1., 0.),
        (0.1, 0.5, 1., -1.),
        (f64::NAN, 0.5, 1., 1.),
        (0.1, f64::INFINITY, 1., 1.),
        (0.1, 0.5, f64::INFINITY, 1.),
        (0.1, 0.5, 1., f64::NAN),
        (1e-30, 0.5, 1., 1.),
        (0.1, f64::MIN_POSITIVE, 1., f64::MAX),
    ] {
        assert!(
            Grid::new(h, r, time, speed).is_err(),
            "{h}, {r}, {time}, {speed}"
        );
    }
}

#[test]
fn profiles_match_all_three_initial_conditions() {
    for (x, expected) in [(-2., 2.), (-1., 2.), (0., 1.), (1., 0.), (2., 0.)] {
        close(Profile::SmoothStep.value(x), expected, 1e-15);
    }
    close(
        Profile::SmoothStep.value(0.5),
        1. - std::f64::consts::FRAC_1_SQRT_2,
        1e-15,
    );
    for x in [-10_f64, -1., 0., 1., 10.] {
        close(
            Profile::Bump.value(x),
            8. / (x.exp() + (-x).exp()).powi(2),
            1e-15,
        );
    }
    assert_eq!(Profile::Bump.value(1000.), 0.);
    assert_eq!(Profile::Bump.value(-1000.), 0.);
    assert_eq!(Profile::Step.value(-f64::EPSILON), 2.);
    assert_eq!(Profile::Step.value(0.), 0.);
    assert_eq!(Profile::Step.value(1.), 0.);
    for profile in Profile::PROFILES {
        assert_eq!(profile.exact(3., 2., 1.5), profile.value(0.));
    }
}

#[test]
fn zero_time_returns_the_initial_data() {
    let grid = Grid::new(0.5, 0.8, 0., 1.).unwrap();
    for profile in Profile::PROFILES {
        let result = solve(&grid, profile).unwrap();
        assert_eq!(result.time, 0.);
        assert_eq!(result.steps, 0);
        assert!(!result.stopped_at_boundary);
        let initial: Vec<_> = (0..=grid.intervals())
            .map(|j| profile.value(grid.x(j)))
            .collect();
        assert_eq!(result.godunov, initial);
        assert_eq!(result.lax, initial);
        assert_eq!(result.implicit, initial);
    }
}

#[test]
fn all_schemes_satisfy_their_one_step_difference_equations() {
    let grid = Grid::new(0.5, 0.6, 0.3, 1.).unwrap();
    let r = grid.courant();
    for profile in Profile::PROFILES {
        let result = solve(&grid, profile).unwrap();
        assert_eq!(result.steps, 1);
        for j in 1..grid.intervals() {
            let old = profile.value(grid.x(j));
            let old_left = profile.value(grid.x(j - 1));
            let old_right = profile.value(grid.x(j + 1));
            close(
                result.lax[j] - (old_right + old_left) / 2. + r / 2. * (old_right - old_left),
                0.,
                1e-15,
            );
            close(result.godunov[j] - old + r * (old - old_left), 0., 1e-15);
            close(
                result.implicit[j] - old
                    + r / 2. * (result.implicit[j + 1] - result.implicit[j - 1]),
                0.,
                1e-15,
            );
        }
    }
}

#[test]
fn fixed_endpoints_are_preserved_even_for_the_noncompact_profile() {
    let grid = Grid::new(0.5, 0.8, 3., 1.).unwrap();
    for profile in Profile::PROFILES {
        let result = solve(&grid, profile).unwrap();
        for values in [&result.godunov, &result.lax, &result.implicit] {
            assert_eq!(values.len(), grid.intervals() + 1);
            assert_eq!(values[0], profile.value(X_MIN));
            assert_eq!(values[grid.intervals()], profile.value(X_MAX));
            assert!(values.iter().all(|value| value.is_finite()));
        }
    }
}

#[test]
fn explicit_schemes_with_unit_courant_number_shift_by_one_node_per_step() {
    let grid = Grid::new(0.5, 1., 1., 1.).unwrap();
    for profile in Profile::PROFILES {
        let result = solve(&grid, profile).unwrap();
        assert_eq!(result.steps, 2);
        for j in 1..grid.intervals() {
            let expected = profile.value(grid.x(j.saturating_sub(2)));
            assert_eq!(result.godunov[j], expected);
            assert_eq!(result.lax[j], expected);
        }
    }
}

#[test]
fn final_short_step_hits_the_requested_time_and_uses_its_own_courant_number() {
    let grid = Grid::new(0.5, 0.8, 0.55, 1.).unwrap();
    let result = solve(&grid, Profile::Bump).unwrap();
    assert_eq!(result.time, 0.55);
    assert_eq!(result.steps, 2);
    assert!(!result.stopped_at_boundary);
    let r1 = 0.8;
    let r2 = (0.55 - 0.4) / 0.5;
    let first_result = solve(&Grid::new(0.5, 0.8, 0.4, 1.).unwrap(), Profile::Bump).unwrap();
    for j in 1..grid.intervals() {
        close(
            result.lax[j],
            (first_result.lax[j + 1] + first_result.lax[j - 1]) / 2.
                - r2 / 2. * (first_result.lax[j + 1] - first_result.lax[j - 1]),
            1e-15,
        );
    }
    for j in 2..grid.intervals() {
        let old = |k| Profile::Bump.value(grid.x(k));
        let first = |k| (1. - r1) * old(k) + r1 * old(k - 1);
        close(
            result.godunov[j],
            (1. - r2) * first(j) + r2 * first(j - 1),
            1e-15,
        );
    }
}

#[test]
fn explicit_schemes_satisfy_the_maximum_principle_for_stable_courant_numbers() {
    for r in [0.2, 0.8, 1.] {
        let grid = Grid::new(0.5, r, 2., 1.).unwrap();
        for profile in Profile::PROFILES {
            let result = solve(&grid, profile).unwrap();
            for values in [&result.godunov, &result.lax] {
                assert!(values.iter().all(|&u| (0. ..=2.).contains(&u)));
            }
        }
    }
}

#[test]
fn all_schemes_converge_on_the_smooth_profiles() {
    for profile in [Profile::SmoothStep, Profile::Bump] {
        let errors = |h| {
            let grid = Grid::new(h, 0.5, 1., 1.).unwrap();
            let result = solve(&grid, profile).unwrap();
            [&result.godunov, &result.lax, &result.implicit].map(|values| {
                values
                    .iter()
                    .enumerate()
                    .map(|(j, u)| (u - profile.exact(grid.x(j), result.time, grid.speed())).abs())
                    .fold(0., f64::max)
            })
        };
        let coarse = errors(0.2);
        let fine = errors(0.1);
        for method in 0..3 {
            assert!(
                fine[method] < 0.7 * coarse[method],
                "{profile:?}: {coarse:?}, {fine:?}"
            );
        }
    }
}

#[test]
fn supercritical_courant_numbers_remain_available_for_instability_experiments() {
    let grid = Grid::new(0.5, 2., 1., 1.).unwrap();
    let result = solve(&grid, Profile::Step).unwrap();
    assert_eq!(result.steps, 1);
    let j = 10;
    assert_eq!(result.godunov[j], 4.);
    assert_eq!(result.lax[j], 3.);
    assert_eq!(result.lax[j - 1], 3.);
    close(
        result.implicit[j] + (result.implicit[j + 1] - result.implicit[j - 1]),
        0.,
        1e-15,
    );
}

#[test]
fn calculation_stops_when_a_numerical_disturbance_approaches_the_right_boundary() {
    let grid = Grid::new(0.5, 0.8, 100., 1.).unwrap();
    for profile in Profile::PROFILES {
        let result = solve(&grid, profile).unwrap();
        assert!(result.stopped_at_boundary, "{profile:?}");
        assert!(result.time < grid.final_time());
        assert!(result.time > 0.);
        let j = grid.intervals() - 1;
        assert!(
            (result.godunov[j] - profile.value(X_MAX)).abs() >= BOUNDARY_TOLERANCE
                || (result.lax[j] - profile.value(X_MAX)).abs() >= BOUNDARY_TOLERANCE
                || (result.implicit[j] - profile.value(X_MAX)).abs() >= BOUNDARY_TOLERANCE
                || (profile.exact(X_MAX, result.time, 1.) - profile.value(X_MAX)).abs()
                    >= BOUNDARY_TOLERANCE * 0.99,
            "{profile:?}: t={}",
            result.time
        );
    }
}

#[test]
fn the_smallest_grid_includes_both_boundaries_in_the_implicit_equation() {
    let grid = Grid::new(17.5, 0.2, 0.7, 1.).unwrap();
    let result = solve(&grid, Profile::Bump).unwrap();
    let q = result.time / (2. * grid.step());
    let expected = Profile::Bump.value(grid.x(1))
        + q * (Profile::Bump.value(X_MIN) - Profile::Bump.value(X_MAX));
    close(result.implicit[1], expected, 1e-18);
    assert_eq!(result.implicit[0], Profile::Bump.value(X_MIN));
    assert_eq!(result.implicit[2], Profile::Bump.value(X_MAX));
}

#[test]
fn the_implicit_outflow_boundary_contributes_even_when_the_pulse_tail_is_tiny() {
    let grid = Grid::new(0.5, 0.6, 0.3, 1.).unwrap();
    let result = solve(&grid, Profile::Bump).unwrap();
    let j = grid.intervals() - 1;
    let expected = Profile::Bump.value(grid.x(j))
        - grid.courant() / 2. * (Profile::Bump.value(X_MAX) - result.implicit[j - 1]);
    close(result.implicit[j], expected, expected.abs() * 1e-14);
}

#[test]
fn the_last_implicit_step_uses_the_shortened_time_interval() {
    let first_grid = Grid::new(0.5, 0.8, 0.4, 1.).unwrap();
    let final_grid = Grid::new(0.5, 0.8, 0.55, 1.).unwrap();
    let first = solve(&first_grid, Profile::Bump).unwrap();
    let result = solve(&final_grid, Profile::Bump).unwrap();
    let q = (0.55 - 0.4) / (2. * final_grid.step());
    for j in 1..final_grid.intervals() {
        close(
            result.implicit[j] - first.implicit[j]
                + q * (result.implicit[j + 1] - result.implicit[j - 1]),
            0.,
            1e-15,
        );
    }
}

#[test]
fn even_a_large_time_step_cannot_pass_the_exact_front_arrival_time() {
    let grid = Grid::new(0.5, 100., 100., 1.).unwrap();
    for (profile, limit) in [(Profile::SmoothStep, 29.), (Profile::Step, 30.)] {
        let result = solve(&grid, profile).unwrap();
        assert_eq!(result.time, limit);
        assert_eq!(result.steps, 1);
        assert!(result.stopped_at_boundary);
    }
    let pulse = solve(&grid, Profile::Bump).unwrap();
    close(
        Profile::Bump.exact(X_MAX, pulse.time, 1.),
        BOUNDARY_TOLERANCE,
        1e-19,
    );
    assert!(pulse.stopped_at_boundary);
}

#[test]
fn an_overflowing_unstable_calculation_returns_an_error() {
    let grid = Grid::new(0.01, 2., 100., 1.).unwrap();
    let error = solve(&grid, Profile::SmoothStep).unwrap_err();
    assert!(error.contains("Non-finite"), "{error}");
}

#[test]
fn lax_alone_can_trigger_the_common_boundary_stop() {
    let grid = Grid::new(0.5, 0.2, 100., 1.).unwrap();
    let profile = Profile::Step;
    let mut values: Vec<_> = (0..=grid.intervals())
        .map(|j| profile.value(grid.x(j)))
        .collect();
    let mut next = values.clone();
    let mut time = 0.;
    let mut steps = 0;
    let j = grid.intervals() - 1;
    while (values[j] - profile.value(X_MAX)).abs() < BOUNDARY_TOLERANCE {
        for k in 1..grid.intervals() {
            next[k] = (values[k + 1] + values[k - 1]) / 2.
                - grid.courant() * (values[k + 1] - values[k - 1]) / 2.;
        }
        std::mem::swap(&mut values, &mut next);
        time += grid.time_step();
        steps += 1;
        assert!(time < grid.final_time());
    }
    let result = solve(&grid, profile).unwrap();
    assert_eq!(result.time, time);
    assert_eq!(result.steps, steps);
    assert!(result.stopped_at_boundary);
    assert!((result.lax[j] - profile.value(X_MAX)).abs() >= BOUNDARY_TOLERANCE);
    for values in [&result.godunov, &result.implicit] {
        assert!((values[j] - profile.value(X_MAX)).abs() < BOUNDARY_TOLERANCE);
    }
}

#[test]
fn changing_speed_rescales_time_without_changing_the_solution() {
    for profile in Profile::PROFILES {
        let normal = solve(&Grid::new(0.5, 0.8, 2., 1.).unwrap(), profile).unwrap();
        let fast = solve(&Grid::new(0.5, 0.8, 1., 2.).unwrap(), profile).unwrap();
        assert_eq!(normal.steps, fast.steps);
        assert_eq!(normal.godunov, fast.godunov);
        assert_eq!(normal.lax, fast.lax);
        assert_eq!(normal.implicit, fast.implicit);
    }
}
