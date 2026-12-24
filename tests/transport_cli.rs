use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

use mathcomp::transport::{Grid, Profile, solve};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct OutputDir(PathBuf);

impl OutputDir {
    fn new() -> Self {
        Self(std::env::temp_dir().join("opencode").join(format!(
            "mathcomp-transport-test-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        )))
    }
}

impl Drop for OutputDir {
    fn drop(&mut self) {
        if self.0.is_dir() {
            fs::remove_dir_all(&self.0).unwrap();
        } else if self.0.is_file() {
            fs::remove_file(&self.0).unwrap();
        }
    }
}

#[test]
fn no_arguments_opens_the_viewer_without_creating_output_files() {
    let directory = OutputDir::new();
    fs::create_dir_all(&directory.0).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .current_dir(&directory.0)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("h = 0.1"), "{stdout}");
    assert!(stdout.contains("r = 0.5"), "{stdout}");
    assert!(stdout.contains("T = 5"), "{stdout}");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Failed to open viewer"), "{stderr}");
    assert!(!directory.0.join("data").exists());
    assert!(!stdout.contains("out ->"), "{stdout}");
}

#[test]
fn no_gui_without_grid_parameters_exports_default_results() {
    for (args, speed) in [(vec!["--no-gui"], 1.), (vec!["--no-gui", "--a", "2"], 2.)] {
        let directory = OutputDir::new();
        fs::create_dir_all(&directory.0).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_transport"))
            .args(args)
            .current_dir(&directory.0)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        for expected in ["h = 0.1", "r = 0.5", "T = 5", &format!("a = {speed}")] {
            assert!(stdout.contains(expected), "{stdout}");
        }
        let grid = Grid::new(0.1, 0.5, 5., speed).unwrap();
        let exports = directory.0.join("data/transport");
        for profile in Profile::PROFILES {
            let result = solve(&grid, profile).unwrap();
            let csv =
                fs::read_to_string(exports.join(format!("{}.csv", profile.file_stem()))).unwrap();
            assert_eq!(csv.lines().next(), Some("j;x;exact;godunov;lax;implicit"));
            assert_eq!(csv.lines().count(), grid.intervals() + 2);
            for (j, line) in csv.lines().skip(1).enumerate() {
                let values: Vec<f64> = line
                    .split(';')
                    .map(|value| value.parse().unwrap())
                    .collect();
                assert_eq!(
                    values,
                    vec![
                        j as f64,
                        grid.x(j),
                        profile.exact(grid.x(j), result.time, speed),
                        result.godunov[j],
                        result.lax[j],
                        result.implicit[j],
                    ]
                );
            }
            let png = fs::read(exports.join(format!("{}.png", profile.file_stem()))).unwrap();
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        }
        assert_eq!(fs::read_dir(exports).unwrap().count(), 6);
    }
}

#[test]
fn opening_the_viewer_preserves_existing_exports() {
    let directory = OutputDir::new();
    fs::create_dir_all(&directory.0).unwrap();
    for profile in Profile::PROFILES {
        for extension in ["csv", "png"] {
            let path = directory
                .0
                .join(format!("{}.{extension}", profile.file_stem()));
            fs::write(path, "previous export").unwrap();
        }
    }
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .args(["0.5", "0.8", "0.55"])
        .arg(&directory.0)
        .args(["--a", "2"])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Failed to open viewer"), "{stderr}");
    for entry in fs::read_dir(&directory.0).unwrap() {
        assert_eq!(
            fs::read_to_string(entry.unwrap().path()).unwrap(),
            "previous export"
        );
    }
    assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 6);
}

#[test]
fn cli_writes_three_tables_and_three_comparison_plots() {
    let directory = OutputDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .args(["0.5", "0.8", "0.55"])
        .arg(&directory.0)
        .arg("--no-gui")
        .args(["--a", "2"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("T = 0.55"));
    let grid = Grid::new(0.5, 0.8, 0.55, 2.).unwrap();
    for profile in Profile::PROFILES {
        let result = solve(&grid, profile).unwrap();
        let text =
            fs::read_to_string(directory.0.join(format!("{}.csv", profile.file_stem()))).unwrap();
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("j;x;exact;godunov;lax;implicit"));
        for j in 0..=grid.intervals() {
            let columns: Vec<_> = lines.next().unwrap().split(';').collect();
            assert_eq!(columns.len(), 6);
            assert_eq!(columns[0].parse::<usize>().unwrap(), j);
            assert_eq!(columns[1].parse::<f64>().unwrap(), grid.x(j));
            assert_eq!(
                columns[2].parse::<f64>().unwrap(),
                profile.exact(grid.x(j), result.time, grid.speed())
            );
            assert_eq!(columns[3].parse::<f64>().unwrap(), result.godunov[j]);
            assert_eq!(columns[4].parse::<f64>().unwrap(), result.lax[j]);
            assert_eq!(columns[5].parse::<f64>().unwrap(), result.implicit[j]);
        }
        assert!(lines.next().is_none());
        let png = fs::read(directory.0.join(format!("{}.png", profile.file_stem()))).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert!(png.len() > 1000);
    }
    assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 6);
}

#[test]
fn cli_prints_the_initial_function_under_each_profile_name() {
    let directory = OutputDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .args(["0.5", "0.8", "0"])
        .arg(&directory.0)
        .arg("--no-gui")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    for (name, formula) in [
        (
            "Smooth step",
            "ν(x) = {2 if x <= -1; 1 - sin(π*x/2) if -1 < x < 1; 0 if x >= 1}",
        ),
        ("Sech-squared pulse", "ν(x) = 8 / (exp(x) + exp(-x))²"),
        ("Discontinuous step", "ν(x) = {2 if x < 0; 0 if x >= 0}"),
    ] {
        assert!(
            stdout.contains(&format!("[{name}]\n  {formula}\n")),
            "{stdout}"
        );
    }
}

#[test]
fn invalid_cli_input_does_not_create_output() {
    for args in [
        vec!["0", "0.8", "1"],
        vec!["0.3", "0.8", "1"],
        vec!["0.5", "-0.8", "1"],
        vec!["0.5", "0.8", "-1"],
        vec!["NaN", "0.8", "1"],
        vec!["0.5", "0.8", "inf"],
        vec!["h", "0.8", "1"],
        vec!["0.5", "0.8"],
    ] {
        let directory = OutputDir::new();
        let output = Command::new(env!("CARGO_BIN_EXE_transport"))
            .args(args)
            .arg(&directory.0)
            .arg("--no-gui")
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!output.stderr.is_empty());
        assert!(!directory.0.exists());
    }
    for options in [
        vec!["--a"],
        vec!["--a", "0"],
        vec!["--a", "-1"],
        vec!["--unknown"],
    ] {
        let directory = OutputDir::new();
        let output = Command::new(env!("CARGO_BIN_EXE_transport"))
            .args(["0.5", "0.8", "1"])
            .arg(&directory.0)
            .arg("--no-gui")
            .args(options)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!directory.0.exists());
    }
}

#[test]
fn cli_rejects_multiple_output_directories_without_creating_files() {
    let directory = OutputDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .args(["0.5", "0.8", "0"])
        .arg(&directory.0)
        .arg(directory.0.join("unexpected"))
        .arg("--no-gui")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!directory.0.exists());
}

#[test]
fn cli_reports_the_actual_time_after_automatic_stopping() {
    let directory = OutputDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .args(["0.5", "0.8", "100"])
        .arg(&directory.0)
        .arg("--no-gui")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.matches("stopped at the right boundary").count(), 3);
    for profile in Profile::PROFILES {
        let result = solve(&Grid::new(0.5, 0.8, 100., 1.).unwrap(), profile).unwrap();
        assert!(stdout.contains(&format!("actual t = {:.8}", result.time)));
        let text =
            fs::read_to_string(directory.0.join(format!("{}.csv", profile.file_stem()))).unwrap();
        let columns: Vec<_> = text.lines().nth(21).unwrap().split(';').collect();
        assert_eq!(
            columns[2].parse::<f64>().unwrap(),
            profile.exact(5., result.time, 1.)
        );
    }
}

#[test]
fn cli_warns_when_the_godunov_cfl_condition_is_violated() {
    let directory = OutputDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .args(["0.5", "2", "1"])
        .arg(&directory.0)
        .arg("--no-gui")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("CFL"));
}

#[test]
fn cli_reports_filesystem_errors() {
    let directory = OutputDir::new();
    fs::write(&directory.0, "not a directory").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_transport"))
        .args(["0.5", "0.8", "0"])
        .arg(&directory.0)
        .arg("--no-gui")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}
