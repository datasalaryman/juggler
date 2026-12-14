use crate::package;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    time::Instant,
};

#[derive(Deserialize)]
struct Metadata {
    target_directory: PathBuf,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    manifest_path: PathBuf,
    targets: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
}

fn workspace(manifest: &Path) -> Result<(PathBuf, BTreeMap<String, PathBuf>)> {
    // --no-deps limits packages to the selected workspace's members.
    let output = Command::new("cargo")
        .current_dir(manifest.parent().unwrap())
        .args([
            "metadata",
            "--no-deps",
            "--format-version=1",
            "--manifest-path",
        ])
        .arg(manifest)
        .stderr(Stdio::inherit())
        .output()
        .context("cannot run cargo metadata")?;
    ensure!(
        output.status.success(),
        "cargo metadata failed for {}",
        manifest.display()
    );
    let metadata: Metadata = serde_json::from_slice(&output.stdout)?;
    let mut names = BTreeMap::new();
    for package in metadata.packages {
        for target in package.targets {
            if !target.kind.iter().any(|kind| kind == "cdylib") {
                continue;
            }
            let name = target.name.replace('-', "_");
            ensure!(
                names
                    .insert(name.clone(), package.manifest_path.clone())
                    .is_none(),
                "multiple programs would produce {name}.so"
            );
        }
    }
    ensure!(
        !names.is_empty(),
        "no Solana programs found: expected a cdylib target in {} or its workspace",
        manifest.display()
    );
    Ok((metadata.target_directory.join("deploy"), names))
}

fn manifest(path: PathBuf, filename: &str, flag: &str) -> Result<PathBuf> {
    ensure!(
        path.file_name().is_some_and(|s| s == filename) && path.is_file(),
        "expected {filename} at {}; use {flag} to select its location",
        path.display()
    );
    Ok(std::path::absolute(path)?)
}

fn execute(command: &mut Command) -> Result<ExitCode> {
    let status = command
        .status()
        .with_context(|| format!("cannot run {:?}", command.get_program()))?;
    if !status.success() {
        eprintln!(
            "error: {} failed ({status})",
            command.get_program().to_string_lossy()
        );
    }
    Ok(status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .map(ExitCode::from)
        .unwrap_or(ExitCode::FAILURE))
}

struct Programs {
    manifests: Vec<PathBuf>,
    workspace: bool,
    out: PathBuf,
    names: Vec<String>,
}

fn plan_programs(cargo: PathBuf, out: Option<PathBuf>, selected: &[String]) -> Result<Programs> {
    let cargo = manifest(cargo, "Cargo.toml", "--manifest-path")?;
    for tool in ["cargo", "cargo-build-sbf"] {
        which::which(tool)
            .with_context(|| format!("install {tool} and make it available on PATH"))?;
    }
    let (default_out, mut programs) = workspace(&cargo)?;
    let manifests = if selected.is_empty() {
        vec![cargo]
    } else {
        let mut chosen = BTreeMap::new();
        for input in selected {
            let name = input.trim().replace('-', "_");
            let manifest = programs.get(&name).with_context(|| {
                format!(
                    "unknown program {input:?}; available: {}",
                    programs.keys().cloned().collect::<Vec<_>>().join(", ")
                )
            })?;
            chosen.insert(name, manifest.clone());
        }
        programs = chosen;
        programs.values().cloned().collect()
    };
    let out = std::path::absolute(
        out.or_else(|| env::var_os("SBF_OUT_PATH").map(PathBuf::from))
            .unwrap_or(default_out),
    )?;
    ensure!(
        !out.try_exists()? || out.is_dir(),
        "not a directory: {}",
        out.display()
    );

    Ok(Programs {
        manifests,
        workspace: selected.is_empty(),
        out,
        names: programs.into_keys().collect(),
    })
}

fn build_programs(
    Programs {
        manifests,
        workspace,
        out,
        names,
    }: &Programs,
) -> Result<ExitCode> {
    for cargo in manifests {
        let mut command = Command::new("cargo");
        command
            .current_dir(cargo.parent().unwrap())
            .arg("build-sbf");
        if *workspace {
            command.arg("--workspace");
        }
        let code = execute(
            command
                .arg("--manifest-path")
                .arg(cargo)
                .arg("--sbf-out-dir")
                .arg(out),
        )?;
        if code != ExitCode::SUCCESS {
            return Ok(code);
        }
    }
    for name in names {
        for suffix in [".so", "-keypair.json"] {
            let asset = out.join(format!("{name}{suffix}"));
            let info = asset
                .metadata()
                .with_context(|| format!("cannot read program asset {}", asset.display()))?;
            ensure!(
                info.is_file() && info.len() > 0,
                "expected nonempty program asset {}",
                asset.display()
            );
        }
    }

    Ok(ExitCode::SUCCESS)
}

pub fn run(
    cargo: PathBuf,
    package: PathBuf,
    selected: &[String],
    out: Option<PathBuf>,
    dry_run: bool,
) -> Result<ExitCode> {
    let start = Instant::now();
    ensure!(
        env::var_os("JUGGLER_BUILD_ACTIVE").is_none(),
        "recursive build: remove juggler build from scripts.build"
    );
    eprintln!("[1/3] Validating project");
    let package = manifest(package, "package.json", "--package-path")?;
    let manager = package::resolve(&package)?;
    let programs = plan_programs(cargo, out, selected)?;
    if dry_run {
        let Programs {
            manifests,
            workspace,
            out,
            names,
        } = programs;
        for cargo in &manifests {
            println!("Cargo manifest: {}", cargo.display());
        }
        println!("Package manifest: {}", package.display());
        println!(
            "Package manager: {} (from {})",
            manager.name,
            manager.source.display()
        );
        println!("Programs: {}", names.join(", "));
        println!("Asset directory: {}", out.display());
        let flag = if workspace { " --workspace" } else { "" };
        for (i, cargo) in manifests.iter().enumerate() {
            println!(
                "{}. cargo build-sbf{flag} --manifest-path {cargo:?} --sbf-out-dir {out:?}",
                i + 1
            );
        }
        println!("{}. {} run build", manifests.len() + 1, manager.name);
        return Ok(ExitCode::SUCCESS);
    }

    eprintln!("[2/3] Building programs");
    let code = build_programs(&programs)?;
    if code != ExitCode::SUCCESS {
        return Ok(code);
    }
    eprintln!("[3/3] Running {} run build", manager.name);
    let code = execute(
        Command::new(manager.name)
            .current_dir(package.parent().unwrap())
            .env("JUGGLER_BUILD_ACTIVE", "1")
            .env("JUGGLER_PROGRAMS", programs.names.join(","))
            .env("JUGGLER_SBF_OUT_DIR", programs.out)
            .args(["run", "build"]),
    )?;
    if code == ExitCode::SUCCESS {
        eprintln!("Build completed in {:.2}s", start.elapsed().as_secs_f64());
    }
    Ok(code)
}
