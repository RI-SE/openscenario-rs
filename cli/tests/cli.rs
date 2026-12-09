//! Process tests: each row runs the real binary from a new, empty folder, so a path that
//! works only from the repository root fails here.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("data")
        .join(name)
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_openscenario-cli"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the binary starts")
}

#[test]
fn commands_exit_codes_and_output() {
    let dir = tempfile::tempdir().unwrap();
    let valid = fixture("cut_in_101_exam.xosc");
    let valid = valid.to_str().unwrap();

    // The same scenario, with the entities A1 and its references renamed to a name that
    // no entity has.
    let undefined = std::fs::read_to_string(valid)
        .unwrap()
        .replace("entityRef=\"A1\"", "entityRef=\"Phantom\"");
    let undefined_path = dir.path().join("undefined_actor.xosc");
    std::fs::write(&undefined_path, undefined).unwrap();
    let undefined = undefined_path.to_str().unwrap();

    let analysis_fixture = fixture("analysis/scenario.xosc");
    let analysis_fixture = analysis_fixture.to_str().unwrap();

    // (arguments, expected exit code)
    let rows: &[(&[&str], i32)] = &[
        (&["validate", valid], 0),
        (&["validate", undefined], 1),
        (&["validate", "missing.xosc"], 2),
        (&["validate", "--format", "json", undefined], 1),
        (&["inspect", "--format", "json", analysis_fixture], 0),
        (&["inspect", "missing.xosc"], 2),
    ];
    for (args, code) in rows {
        let output = run(dir.path(), args);
        assert_eq!(
            output.status.code(),
            Some(*code),
            "args {args:?}\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let human = run(dir.path(), &["validate", undefined]);
    assert!(String::from_utf8_lossy(&human.stdout).contains("Phantom"));

    let json = run(dir.path(), &["validate", "--format", "json", undefined]);
    let json: serde_json::Value = serde_json::from_slice(&json.stdout).expect("stdout is JSON");
    let has_error_finding = json["files"][0]["findings"]
        .as_array()
        .expect("findings array")
        .iter()
        .any(|finding| finding["severity"] == "Error");
    assert!(has_error_finding, "no Error finding in {json}");

    let inspect = run(
        dir.path(),
        &["inspect", "--format", "json", analysis_fixture],
    );
    let inspect: serde_json::Value =
        serde_json::from_slice(&inspect.stdout).expect("stdout is JSON");
    assert!(inspect.get("header_info").is_some());
}
