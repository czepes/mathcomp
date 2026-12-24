use super::*;

#[cfg(windows)]
#[test]
fn native_windows_window_uses_wgpu_instead_of_glutin() {
    assert_eq!(window_options().renderer.to_string(), "wgpu");
}

#[test]
fn native_window_has_a_minimum_size_and_keeps_its_initial_size() {
    let viewport = window_options().viewport;
    assert_eq!(viewport.min_inner_size, Some(egui::vec2(1000., 600.)));
    assert_eq!(viewport.inner_size, Some(egui::vec2(1400., 800.)));
}

#[test]
fn minimum_window_size_keeps_the_controls_visible_and_the_plot_usable() {
    let size = window_options().viewport.min_inner_size.unwrap();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let mut app = App::new(view(0.), PathBuf::new());
    let ctx = egui::Context::default();
    for selected in 0..Profile::PROFILES.len() {
        app.view.select_profile(selected).unwrap();
        render_at_size(&mut app, &ctx, vec![], size);
        let output = render_at_size(&mut app, &ctx, vec![], size);
        assert!(app.status.is_empty(), "{}", app.status);
        assert!(output.shapes.len() > 100);
        for label in [
            "Apply parameters",
            "Initial t",
            "Final t",
            "Save slice (CSV + PNG)",
        ] {
            assert!(
                output.shapes.iter().any(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == label => {
                        screen.contains_rect(text.visual_bounding_rect())
                            && shape.clip_rect.contains_rect(text.visual_bounding_rect())
                    }
                    _ => false,
                }),
                "{label} is not fully visible for profile {selected}"
            );
        }
    }
}

fn view(final_time: f64) -> View {
    let grid = Grid::new(0.5, 0.8, final_time, 1.).unwrap();
    View::new(grid).unwrap()
}

#[test]
fn changing_parameters_recomputes_all_profiles_and_preserves_the_current_slice() {
    let mut view = view(2.);
    for selected in 0..3 {
        view.select_profile(selected).unwrap();
        view.seek(1.137).unwrap();
        view.reconfigure(0.25, 0.6, 2.).unwrap();
        assert_eq!(view.selected, selected);
        assert_eq!(view.grid.step(), 0.25);
        assert_eq!(view.grid.courant(), 0.6);
        assert_eq!(view.grid.speed(), 2.);
        assert_eq!(view.grid.final_time(), 2.);
        assert_eq!(view.grid.time_step(), 0.075);
        assert_eq!(view.solution.time, 1.137);
        let expected = solve(&Grid::new(0.25, 0.6, 1.137, 2.).unwrap(), view.profile()).unwrap();
        assert_solution_eq(&view.solution, &expected);
        for (profile, end) in &view.finals {
            let expected = solve(&Grid::new(0.25, 0.6, 15., 2.).unwrap(), *profile).unwrap();
            assert_solution_eq(end, &expected);
        }
        view.reconfigure(0.5, 0.8, 1.).unwrap();
    }
}

fn assert_solution_eq(actual: &Solution, expected: &Solution) {
    assert_eq!(actual.time, expected.time);
    assert_eq!(actual.steps, expected.steps);
    assert_eq!(actual.stopped_at_boundary, expected.stopped_at_boundary);
    assert_eq!(actual.godunov, expected.godunov);
    assert_eq!(actual.lax, expected.lax);
    assert_eq!(actual.implicit, expected.implicit);
}

#[test]
fn changing_parameters_clamps_time_to_the_new_boundary_limit() {
    let mut view = view(0.);
    view.select_profile(2).unwrap();
    view.seek(view.limit()).unwrap();
    let old_time = view.solution.time;
    view.reconfigure(0.25, 0.5, 4.).unwrap();
    assert_eq!(view.profile(), Profile::Step);
    assert!(view.limit() < old_time);
    assert_solution_eq(&view.solution, &view.finals[2].1);
    view.reconfigure(0.5, 0.8, 0.5).unwrap();
    assert!(view.solution.time < view.limit());
    let expected = solve(
        &Grid::new(0.5, 0.8, view.solution.time, 0.5).unwrap(),
        Profile::Step,
    )
    .unwrap();
    assert_solution_eq(&view.solution, &expected);
}

#[test]
fn invalid_parameters_or_failed_calculation_preserve_the_entire_view() {
    let mut view = view(2.);
    view.select_profile(1).unwrap();
    let original = format!("{:?}", view.solution);
    let limits: Vec<_> = view.finals.iter().map(|(_, end)| end.time).collect();
    for (h, r, a) in [
        (0., 0.8, 1.),
        (0.3, 0.8, 1.),
        (0.5, -1., 1.),
        (0.5, 0.8, 0.),
        (0.5, 0.8, -1.),
        (f64::NAN, 0.8, 1.),
        (0.5, f64::INFINITY, 1.),
        (0.5, 0.8, f64::NAN),
        (0.01, 2., 1.),
    ] {
        assert!(view.reconfigure(h, r, a).is_err(), "{h}, {r}, {a}");
        assert_eq!(view.selected, 1);
        assert_eq!(view.grid.step(), 0.5);
        assert_eq!(view.grid.courant(), 0.8);
        assert_eq!(view.grid.speed(), 1.);
        assert_eq!(format!("{:?}", view.solution), original);
        assert_eq!(
            view.finals
                .iter()
                .map(|(_, end)| end.time)
                .collect::<Vec<_>>(),
            limits
        );
    }
}

#[test]
fn gui_time_range_and_solutions_do_not_depend_on_cli_final_time() {
    let mut short = view(0.);
    let mut long = view(100.);
    for index in 0..Profile::PROFILES.len() {
        short.select_profile(index).unwrap();
        long.select_profile(index).unwrap();
        assert_eq!(short.limit(), long.limit());
        assert!(short.limit() > 5.);
        for time in [5., 0.137, 10.] {
            short.seek(time).unwrap();
            long.seek(time).unwrap();
            let expected = solve(&Grid::new(0.5, 0.8, time, 1.).unwrap(), short.profile()).unwrap();
            assert_eq!(short.solution.time, time);
            assert_eq!(short.solution.steps, expected.steps);
            assert_eq!(short.solution.godunov, expected.godunov);
            assert_eq!(short.solution.lax, expected.lax);
            assert_eq!(short.solution.implicit, expected.implicit);
            assert_eq!(short.solution.godunov, long.solution.godunov);
            assert_eq!(short.solution.lax, long.solution.lax);
            assert_eq!(short.solution.implicit, long.solution.implicit);
        }
    }
}

#[test]
fn gui_boundary_time_scales_with_transport_speed() {
    for speed in [0.5, 2.] {
        let mut view = View::new(Grid::new(0.5, 0.8, 0., speed).unwrap()).unwrap();
        for (index, profile) in Profile::PROFILES.into_iter().enumerate() {
            view.select_profile(index).unwrap();
            let expected =
                solve(&Grid::new(0.5, 0.8, 100. / speed, speed).unwrap(), profile).unwrap();
            assert!(expected.stopped_at_boundary);
            assert_eq!(view.limit(), expected.time);
            view.seek(view.limit()).unwrap();
            assert_eq!(view.solution.godunov, expected.godunov);
            assert_eq!(view.solution.lax, expected.lax);
            assert_eq!(view.solution.implicit, expected.implicit);
        }
    }
}

#[test]
fn initial_view_shows_the_first_profile_at_its_actual_final_time() {
    for final_time in [0., 2., 100.] {
        let view = view(final_time);
        assert_eq!(view.profile(), Profile::SmoothStep);
        let expected = solve(&view.grid, view.profile()).unwrap();
        assert_eq!(view.solution.time, expected.time);
        assert_eq!(view.solution.steps, expected.steps);
        assert_eq!(view.solution.godunov, expected.godunov);
        assert_eq!(view.solution.lax, expected.lax);
        assert_eq!(view.solution.implicit, expected.implicit);
    }
}

#[test]
fn parameter_edits_are_applied_together_and_errors_leave_the_plot_usable() {
    let mut app = App::new(view(2.), PathBuf::new());
    assert_eq!(app.parameters.h, 0.5);
    assert_eq!(app.parameters.r, 0.8);
    assert_eq!(app.parameters.a, 1.);
    app.view.select_profile(1).unwrap();
    app.parameters = Parameters {
        h: 0.25,
        r: 0.5,
        a: 2.,
    };
    assert_eq!(app.view.grid.step(), 0.5);
    app.apply_parameters();
    assert!(app.status.is_empty(), "{}", app.status);
    assert_eq!(app.view.profile(), Profile::Bump);
    assert_eq!(app.view.grid.step(), 0.25);
    assert_eq!(app.view.grid.courant(), 0.5);
    assert_eq!(app.view.grid.speed(), 2.);
    assert_eq!(app.view.solution.time, 2.);
    let original = format!("{:?}", app.view.solution);
    app.parameters.h = 0.3;
    app.apply_parameters();
    assert!(app.status.contains("integer multiple"), "{}", app.status);
    assert_eq!(format!("{:?}", app.view.solution), original);
    assert_eq!(app.view.grid.step(), 0.25);
    app.view.seek(0.137).unwrap();
    app.parameters.h = 0.5;
    app.parameters.r = 1.1;
    app.apply_parameters();
    assert!(app.status.is_empty(), "{}", app.status);
    assert_eq!(app.view.grid.courant(), 1.1);
    assert_eq!(app.view.solution.time, 0.137);
}

fn render(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
    render_at_size(app, ctx, events, egui::vec2(1400., 800.))
}

fn render_at_size(
    app: &mut App,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    size: egui::Vec2,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    )
}

fn click_button(app: &mut App, ctx: &egui::Context, label: &str) {
    let output = render(app, ctx, vec![]);
    let button = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == label => {
                Some(text.visual_bounding_rect().center())
            }
            _ => None,
        })
        .expect("Button must be visible");
    for pressed in [true, false] {
        render(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(button),
                egui::Event::PointerButton {
                    pos: button,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
}

#[test]
fn apply_button_recalculates_the_plot_and_displays_the_derived_time_step() {
    let mut app = App::new(view(2.), PathBuf::new());
    let ctx = egui::Context::default();
    render(&mut app, &ctx, vec![]);
    app.parameters = Parameters {
        h: 0.25,
        r: 0.5,
        a: 2.,
    };
    render(&mut app, &ctx, vec![]);
    assert_eq!(app.view.grid.step(), 0.5);
    click_button(&mut app, &ctx, "Apply parameters");
    assert!(app.status.is_empty(), "{}", app.status);
    assert_eq!(app.view.grid.step(), 0.25);
    assert_eq!(app.view.grid.courant(), 0.5);
    assert_eq!(app.view.grid.speed(), 2.);
    let expected = solve(&Grid::new(0.25, 0.5, 2., 2.).unwrap(), app.view.profile()).unwrap();
    assert_solution_eq(&app.view.solution, &expected);
    let output = render(&mut app, &ctx, vec![]);
    assert!(output.shapes.iter().any(|shape| match &shape.shape {
        egui::Shape::Text(text) => text.galley.text().contains("τ = r*h/a = 0.0625, N = 140"),
        _ => false,
    }));
}

#[test]
fn viewer_renders_controls_and_plots_without_a_display_server() {
    let mut app = App::new(view(0.), PathBuf::new());
    let ctx = egui::Context::default();
    for index in 0..3 {
        app.view.select_profile(index).unwrap();
        let output = render(&mut app, &ctx, vec![]);
        assert!(output.shapes.len() > 100);
        assert!(app.status.is_empty(), "{}", app.status);
    }
}

#[test]
fn saving_a_slice_updates_the_same_csv_and_png_only_on_request() {
    let directory = std::env::temp_dir().join("opencode").join(format!(
        "mathcomp-transport-slice-test-{}",
        std::process::id()
    ));
    assert!(!directory.exists());
    let mut app = App::new(view(2.), directory.clone());
    let ctx = egui::Context::default();
    render(&mut app, &ctx, vec![]);
    app.view.select_profile(1).unwrap();
    app.view.seek(0.137).unwrap();
    render(&mut app, &ctx, vec![]);
    assert!(!directory.exists());
    click_button(&mut app, &ctx, "Save slice (CSV + PNG)");
    assert!(app.status.starts_with("Saved t = 0.137"), "{}", app.status);
    let csv = directory.join("bump.csv");
    let png = directory.join("bump.png");
    let original_csv = std::fs::read(&csv).unwrap();
    let original_png = std::fs::read(&png).unwrap();
    app.parameters = Parameters {
        h: 0.25,
        r: 0.5,
        a: 2.,
    };
    click_button(&mut app, &ctx, "Apply parameters");
    assert!(app.status.is_empty(), "{}", app.status);
    app.view.seek(0.537).unwrap();
    render(&mut app, &ctx, vec![]);
    assert_eq!(std::fs::read(&csv).unwrap(), original_csv);
    assert_eq!(std::fs::read(&png).unwrap(), original_png);
    click_button(&mut app, &ctx, "Save slice (CSV + PNG)");
    assert!(app.status.starts_with("Saved t = 0.537"), "{}", app.status);
    assert!(
        app.status
            .contains(&directory.join("bump").display().to_string())
    );
    let saved_csv = std::fs::read(&csv).unwrap();
    assert_ne!(saved_csv, original_csv);
    let text = String::from_utf8(saved_csv.clone()).unwrap();
    assert_eq!(text.lines().count(), app.view.grid.intervals() + 2);
    for (j, line) in text.lines().skip(1).enumerate() {
        let columns: Vec<f64> = line.split(';').map(|s| s.parse().unwrap()).collect();
        assert_eq!(columns[0], j as f64);
        assert_eq!(columns[1], app.view.grid.x(j));
        assert_eq!(
            columns[2],
            Profile::Bump.exact(app.view.grid.x(j), 0.537, 2.)
        );
        assert_eq!(columns[3], app.view.solution.godunov[j]);
        assert_eq!(columns[4], app.view.solution.lax[j]);
        assert_eq!(columns[5], app.view.solution.implicit[j]);
    }
    let saved_png = std::fs::read(&png).unwrap();
    assert_eq!(&saved_png[..8], b"\x89PNG\r\n\x1a\n");
    assert_ne!(saved_png, original_png);
    assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 2);
    let expected_directory = directory.join("expected");
    let grid = Grid::new(0.25, 0.5, 0.537, 2.).unwrap();
    let expected = solve(&grid, Profile::Bump).unwrap();
    save_result(&expected_directory, &grid, Profile::Bump, &expected).unwrap();
    assert_eq!(
        std::fs::read(expected_directory.join("bump.png")).unwrap(),
        saved_png
    );
    app.parameters.h = 0.3;
    click_button(&mut app, &ctx, "Apply parameters");
    assert!(!app.status.is_empty());
    click_button(&mut app, &ctx, "Save slice (CSV + PNG)");
    assert!(app.status.starts_with("Saved t = 0.537"), "{}", app.status);
    assert_eq!(std::fs::read(&csv).unwrap(), saved_csv);
    assert_eq!(std::fs::read(&png).unwrap(), saved_png);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn arbitrary_time_uses_the_solver_with_a_shortened_last_step() {
    let mut view = view(2.);
    for time in [0., 0.137, 1.123, 0.4, 2.] {
        view.seek(time).unwrap();
        let expected = solve(&Grid::new(0.5, 0.8, time, 1.).unwrap(), view.profile()).unwrap();
        assert_eq!(view.solution.time, time);
        assert_eq!(view.solution.steps, expected.steps);
        assert_eq!(view.solution.godunov, expected.godunov);
        assert_eq!(view.solution.lax, expected.lax);
        assert_eq!(view.solution.implicit, expected.implicit);
    }
}

#[test]
fn invalid_time_leaves_the_displayed_solution_unchanged() {
    let mut view = view(2.);
    for time in [-1., view.limit() + 0.001, f64::NAN, f64::INFINITY] {
        assert!(view.seek(time).is_err());
        assert_eq!(view.solution.time, 2.);
    }
}

#[test]
fn each_profile_is_limited_by_its_actual_boundary_stop() {
    let mut view = view(100.);
    for index in [2, 1, 0] {
        view.select_profile(index).unwrap();
        let (profile, end) = &view.finals[index];
        assert_eq!(view.profile(), *profile);
        assert_eq!(view.limit(), end.time);
        assert!(view.limit() < 100.);
        assert!(view.seek(view.limit() + 0.01).is_err());
        view.seek(view.limit()).unwrap();
        assert_eq!(view.solution.godunov, view.finals[index].1.godunov);
        assert_eq!(view.solution.lax, view.finals[index].1.lax);
        assert_eq!(view.solution.implicit, view.finals[index].1.implicit);
    }
}

#[test]
fn changing_profile_clamps_time_and_recomputes_all_schemes() {
    let mut view = view(100.);
    view.select_profile(2).unwrap();
    view.seek(view.limit()).unwrap();
    view.select_profile(1).unwrap();
    assert_eq!(view.solution.time, view.limit());
    view.seek(0.137).unwrap();
    view.select_profile(0).unwrap();
    assert_eq!(view.solution.time, 0.137);
    let expected = solve(
        &Grid::new(0.5, 0.8, 0.137, 1.).unwrap(),
        Profile::SmoothStep,
    )
    .unwrap();
    assert_eq!(view.solution.godunov, expected.godunov);
    assert_eq!(view.solution.lax, expected.lax);
    assert_eq!(view.solution.implicit, expected.implicit);
}

#[test]
fn zero_cli_duration_starts_at_zero_but_allows_later_slices_for_every_profile() {
    let mut view = view(0.);
    for index in 0..3 {
        view.select_profile(index).unwrap();
        view.seek(0.).unwrap();
        assert!(view.limit() > 0.);
        assert_eq!(view.solution.steps, 0);
        assert_eq!(view.solution.godunov, view.solution.lax);
        assert_eq!(view.solution.godunov, view.solution.implicit);
        view.seek(0.01).unwrap();
        assert_eq!(view.solution.time, 0.01);
        assert_eq!(view.solution.steps, 1);
    }
}
