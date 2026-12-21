use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

// Make a new directory per test. Only remove files that this test created.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let id = std::process::id();
        let path = std::env::temp_dir().join(format!("plot-mm-{id}-{name}"));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn run(&self, input: &str) -> Output {
        fs::write(self.0.join("input.txt"), input).unwrap();
        Command::new(env!("CARGO_BIN_EXE_plot-mm"))
            .current_dir(&self.0)
            .args(["input.txt", "out.svg"])
            .output()
            .unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        for file in ["input.txt", "out.svg"] {
            let _ = fs::remove_file(self.0.join(file));
        }
        let _ = fs::remove_dir(&self.0);
    }
}

#[test]
fn gives_usage_without_arguments() {
    let out = Command::new(env!("CARGO_BIN_EXE_plot-mm")).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
}

#[test]
fn writes_svg_and_reports_distances() {
    let dir = Scratch::new("success");
    let out = dir.run("0,0 3,4\n6,8 6,9");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "Paths: 2 | Pen down: 6.00 mm | Pen up: 5.00 mm"
    );
    let svg = fs::read_to_string(dir.0.join("out.svg")).unwrap();
    assert_eq!(svg.matches("<polyline ").count(), 2);
}

#[test]
fn rejects_bad_input_before_creating_a_file() {
    let dir = Scratch::new("invalid");
    let out = dir.run("# first line\n1,2 149,3");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("line 2:"));
    assert!(!dir.0.join("out.svg").exists());
}

#[test]
fn refuses_to_replace_existing_file() {
    let dir = Scratch::new("exists");
    let path = dir.0.join("out.svg");
    fs::write(&path, "keep me").unwrap();
    let out = dir.run("1,2 3,4");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("out.svg"));
    assert_eq!(fs::read_to_string(path).unwrap(), "keep me");
}
