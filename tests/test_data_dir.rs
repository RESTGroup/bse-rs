//! Exercise discovery in fresh processes so cached paths cannot mask a probe.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn explicit_data_dir_skips_python_discovery() {
    let data_dir = bse::api::get_bse_data_dir().expect("BSE test data required");
    let dir = std::env::temp_dir().join(format!("bse-discovery-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let probe = dir.join("python3");
    let marker = dir.join("invoked");
    fs::write(&probe, "#!/bin/sh\n: > \"$MARKER\"\necho \"$TEST_DATA\"\n").unwrap();
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o700)).unwrap();

    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_bse-rs"))
            .env_remove("BSE_DATA_DIR")
            .env_remove("CARGO_MANIFEST_DIR")
            .env("PATH", &dir)
            .env("MARKER", &marker)
            .env("TEST_DATA", &data_dir)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    };

    run(&["--data-dir", &data_dir, "--source", "local", "get-basis", "def2-svp", "json", "--elements", "H"]);
    assert!(!marker.exists(), "library lookup probed Python");
    run(&["--data-dir", &data_dir, "get-family", "def2-svp"]);
    assert!(!marker.exists(), "CLI metadata lookup probed Python");

    // Positive control: without an explicit directory the probe must be
    // reachable.
    run(&["get-data-dir"]);
    assert!(marker.exists());
    fs::remove_file(marker).unwrap();
    fs::remove_file(probe).unwrap();
    fs::remove_dir(dir).unwrap();
}
