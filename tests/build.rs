#![cfg(unix)]

use std::{env, fs, os::unix::fs::PermissionsExt, path::Path, process::Command};
use tempfile::TempDir;

fn executable(path: &Path, script: &str) {
    fs::write(path, format!("#!/bin/sh\nset -eu\n{script}")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

// Use real Cargo metadata, but no SBF toolchain or JavaScript installation.
fn project() -> (TempDir, Command) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    for dir in [".git", "bin", "contracts/src", "client"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(
        root.join("contracts/Cargo.toml"),
        r#"[package]
name = "my-program"
version = "0.1.0"
edition = "2021"
[lib]
crate-type = ["cdylib"]
"#,
    )
    .unwrap();
    fs::write(root.join("contracts/src/lib.rs"), "").unwrap();
    fs::write(
        root.join("client/package.json"),
        r#"{"scripts":{"build":"tsc"}}"#,
    )
    .unwrap();
    fs::write(root.join("pnpm-lock.yaml"), "").unwrap();
    executable(
        &root.join("bin/cargo-build-sbf"),
        r#"
test "$PWD" = "$ROOT/contracts"
mkdir -p "$ROOT/assets"
echo elf > "$ROOT/assets/my_program.so"
echo key > "$ROOT/assets/my_program-keypair.json"
"#,
    );
    executable(
        &root.join("bin/pnpm"),
        r#"
test "$PWD" = "$ROOT/client"
test "$*" = 'run build'
test "$JUGGLER_SBF_OUT_DIR" = "$ROOT/assets"
test -s "$JUGGLER_SBF_OUT_DIR/my_program.so"
test "$JUGGLER_BUILD_ACTIVE" = 1
touch "$ROOT/js-ran"
exit 42
"#,
    );
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_juggler"));
    let path = env::var_os("PATH").unwrap();
    let paths = std::iter::once(root.join("bin")).chain(env::split_paths(&path));
    cmd.current_dir(&root)
        .env("ROOT", &root)
        .env("PATH", env::join_paths(paths).unwrap())
        .args([
            "build",
            "--manifest-path",
            "contracts/Cargo.toml",
            "--package-path",
            "client/package.json",
            "--sbf-out-dir",
            "assets",
        ]);
    (tmp, cmd)
}

#[test]
fn directory_and_current_project_find_the_same_nested_program() {
    let (tmp, cmd) = project();
    let root = tmp.path();
    fs::rename(root.join("contracts"), root.join("client/program")).unwrap();
    let run = |cwd: &Path, args: &[&str]| {
        let out = Command::new(cmd.get_program())
            .envs(cmd.get_envs().map(|(key, value)| (key, value.unwrap())))
            .current_dir(cwd)
            .arg("build")
            .args(args)
            .arg("--dry-run")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };
    assert_eq!(run(root, &["client"]), run(&root.join("client"), &[]));
}

#[test]
fn anchor_is_a_fallback_and_can_be_selected_explicitly() {
    let (tmp, cmd) = project();
    let client = tmp.path().join("client");
    fs::rename(tmp.path().join("contracts"), client.join("anchor")).unwrap();
    let plan = |args: &[&str]| {
        let output = Command::new(cmd.get_program())
            .envs(cmd.get_envs().map(|(key, value)| (key, value.unwrap())))
            .current_dir(tmp.path())
            .args(["build", "client", "--dry-run"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    let anchor = plan(&[]);
    assert!(anchor.contains("client/anchor/Cargo.toml"));
    for dir in [client.join("program"), client.clone()] {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::copy(client.join("anchor/Cargo.toml"), dir.join("Cargo.toml")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        assert!(plan(&[]).contains(dir.join("Cargo.toml").to_str().unwrap()));
        assert_eq!(plan(&["--manifest-path", "anchor/Cargo.toml"]), anchor);
    }
}

#[test]
fn dry_run_inherits_manager_without_building() {
    let (tmp, mut cmd) = project();
    let out = cmd.arg("--dry-run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("pnpm-lock.yaml"));
    assert!(!tmp.path().join("assets").exists());
    assert!(!tmp.path().join("js-ran").exists());
}

#[test]
fn runs_in_order_and_preserves_js_failure() {
    let (tmp, mut cmd) = project();
    let out = cmd.output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(42),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(tmp.path().join("js-ran").exists());
    assert!(tmp.path().join("assets/my_program-keypair.json").exists());
}

#[test]
fn rejects_missing_keypair_before_js() {
    let (tmp, mut cmd) = project();
    executable(
        &tmp.path().join("bin/cargo-build-sbf"),
        "mkdir ../assets\necho elf > ../assets/my_program.so",
    );
    let out = cmd.output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("my_program-keypair.json"));
    assert!(!tmp.path().join("js-ran").exists());
}

#[test]
fn missing_manager_is_reported_before_missing_cargo_manifest() {
    let (tmp, mut cmd) = project();
    fs::remove_file(tmp.path().join("contracts/Cargo.toml")).unwrap();
    let out = cmd.env("PATH", tmp.path()).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("install pnpm"));
}

#[test]
fn conflicts_require_a_declaration() {
    let (tmp, mut cmd) = project();
    fs::write(tmp.path().join("yarn.lock"), "").unwrap();
    let out = cmd.arg("--dry-run").output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("conflicting lockfiles"));
    fs::write(
        tmp.path().join("package.json"),
        r#"{"packageManager":"pnpm@10.0.0"}"#,
    )
    .unwrap();
    assert!(cmd.output().unwrap().status.success());
}
