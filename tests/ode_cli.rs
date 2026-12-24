use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

use mathcomp::ode::{Grid, Method, analyze};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct OutputDir(PathBuf);

impl OutputDir {
    fn new() -> Self {
        Self(std::env::temp_dir().join("opencode").join(format!(
            "mathcomp-ode-test-{}-{}",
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
fn cli_writes_five_tables_with_the_required_columns() {
    let directory = OutputDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_ode"))
        .args(["0.2", "0.8", "0.02"])
        .arg(&directory.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let grid = Grid::new(0.2, 0.8, 0.02).unwrap();
    for method in Method::METHODS {
        let text =
            fs::read_to_string(directory.0.join(format!("{}.csv", method.file_stem()))).unwrap();
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("j;xⱼ;yₑₓ;δⱼ;pⱼ"));
        for (line, row) in lines.zip(analyze(&grid, method).unwrap()) {
            let columns: Vec<_> = line.split(';').collect();
            assert_eq!(columns.len(), 5);
            assert_eq!(columns[0].parse::<usize>().unwrap(), row.j);
            assert_eq!(columns[1].parse::<f64>().unwrap(), row.x);
            assert_eq!(columns[2].parse::<f64>().unwrap(), row.exact);
            assert_eq!(columns[3].parse::<f64>().unwrap(), row.error);
            match row.order {
                Some(order) => assert_eq!(columns[4].parse::<f64>().unwrap(), order),
                None => assert_eq!(columns[4], "n/a"),
            }
        }
        assert_eq!(text.lines().count(), grid.intervals() + 2);
    }
}

#[test]
fn invalid_cli_input_fails_without_creating_output() {
    for args in [
        vec!["0", "1", "0.3"],
        vec!["0", "1", "0"],
        vec!["0", "1", "NaN"],
        vec!["-6", "0", "3"],
        vec!["-2", "2", "2"],
        vec!["zero", "1", "0.1"],
        vec!["0", "1"],
        vec!["0", "1", "0.1", "extra"],
    ] {
        let directory = OutputDir::new();
        let output = Command::new(env!("CARGO_BIN_EXE_ode"))
            .args(args)
            .arg(&directory.0)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!output.stderr.is_empty());
        assert!(!directory.0.exists());
    }
}

#[test]
fn cli_reports_output_errors() {
    let directory = OutputDir::new();
    fs::write(&directory.0, "not a directory").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ode"))
        .args(["0.2", "0.8", "0.02"])
        .arg(&directory.0)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}

#[test]
fn help_explains_the_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_ode"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("a b h"));
}
