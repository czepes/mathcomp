use super::*;

#[test]
fn plots_display_the_initial_function_for_each_profile() {
    let grid = Grid::new(0.5, 0.8, 0., 1.).unwrap();
    for (profile, formula) in [
        (
            Profile::SmoothStep,
            "ν(x) = {2 if x <= -1; 1 - sin(π*x/2) if -1 < x < 1; 0 if x >= 1}",
        ),
        (Profile::Bump, "ν(x) = 8 / (exp(x) + exp(-x))²"),
        (Profile::Step, "ν(x) = {2 if x < 0; 0 if x >= 0}"),
    ] {
        let result = solve(&grid, profile).unwrap();
        let mut svg = String::new();
        {
            let root = SVGBackend::with_string(&mut svg, (1200, 700)).into_drawing_area();
            draw_plot(&root, &grid, profile, &result).unwrap();
        }
        let escaped = formula.replace('<', "&lt;").replace('>', "&gt;");
        assert!(svg.contains(&escaped), "Missing formula for {profile:?}");
        assert!(svg.contains(profile.name()));
        assert!(svg.contains("h=0.5, r=0.8, a=1, t=0.000000"));
    }
}

#[test]
fn exact_step_plot_preserves_the_jump_at_the_transported_front() {
    assert_eq!(
        exact_line(Profile::Step, 3., 2.),
        vec![(X_MIN, 2.), (6., 2.), (6., 0.), (X_MAX, 0.)]
    );
}

#[test]
fn plot_range_includes_lax_extrema() {
    let grid = Grid::new(0.5, 0.8, 0., 1.).unwrap();
    let mut result = solve(&grid, Profile::Step).unwrap();
    result.lax[1] = -4.;
    result.lax[2] = 6.;
    let range = plot_y_range(&result).unwrap();
    assert!(range.start < -4.);
    assert!(range.end > 6.);
    result.lax[2] = f64::MAX;
    assert!(plot_y_range(&result).is_err());
}

#[test]
fn no_arguments_launches_the_viewer_with_default_parameters() {
    let options = parse_options(&[]).unwrap();
    assert!(options.gui);
    assert_eq!(options.grid.step(), 0.1);
    assert_eq!(options.grid.courant(), 0.5);
    assert_eq!(options.grid.final_time(), 5.);
    assert_eq!(options.grid.speed(), 1.);
    assert_eq!(options.directory, PathBuf::from("data/transport"));
}

#[test]
fn options_without_grid_parameters_keep_defaults_and_apply_overrides() {
    for (args, gui, speed, directory) in [
        (vec!["--no-gui"], false, 1., "data/transport"),
        (vec!["--a", "2"], true, 2., "data/transport"),
        (vec!["--no-gui", "out", "--a", "2"], false, 2., "out"),
    ] {
        let args: Vec<String> = args.into_iter().map(String::from).collect();
        let options = parse_options(&args).unwrap();
        assert_eq!(options.gui, gui);
        assert_eq!(options.grid.step(), 0.1);
        assert_eq!(options.grid.courant(), 0.5);
        assert_eq!(options.grid.final_time(), 5.);
        assert_eq!(options.grid.speed(), speed);
        assert_eq!(options.directory, PathBuf::from(directory));
    }
}

#[test]
fn incomplete_parameters_and_invalid_options_are_rejected() {
    for args in [
        vec!["0.5"],
        vec!["0.5", "0.8"],
        vec!["--a"],
        vec!["--a", "0"],
        vec!["--unknown"],
        vec!["--no-gui", "out", "another"],
    ] {
        let args: Vec<String> = args.into_iter().map(String::from).collect();
        assert!(parse_options(&args).is_err(), "{args:?}");
    }
}

#[test]
fn viewer_opens_by_default_and_can_be_disabled_for_batch_runs() {
    let args: Vec<String> = ["0.5", "0.8", "0"].map(String::from).into();
    assert!(parse_options(&args).unwrap().gui);
    let args: Vec<String> = ["0.5", "0.8", "0", "--no-gui", "out", "--a", "2"]
        .map(String::from)
        .into();
    let options = parse_options(&args).unwrap();
    assert!(!options.gui);
    assert_eq!(options.directory, PathBuf::from("out"));
    assert_eq!(options.grid.speed(), 2.);
}
