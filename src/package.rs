use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

const MANAGERS: &[(&str, &[&str])] = &[
    ("npm", &["package-lock.json", "npm-shrinkwrap.json"]),
    ("pnpm", &["pnpm-lock.yaml"]),
    ("bun", &["bun.lock", "bun.lockb"]),
    ("yarn", &["yarn.lock"]),
];

pub struct Manager {
    pub name: &'static str,
    pub source: PathBuf,
}

fn declaration(value: &Value, path: &Path) -> Result<Manager> {
    let Some(spec) = value.as_str() else {
        bail!(
            "packageManager in {} must be a string (e.g. \"pnpm@10.12.1\")",
            path.display()
        );
    };
    let (requested, version) = spec
        .split_once('@')
        .map_or((spec, None), |(name, version)| (name, Some(version)));
    let Some(&(name, _)) = MANAGERS.iter().find(|&&(name, _)| requested == name) else {
        bail!(
            "unsupported packageManager {spec:?} in {}; use npm, pnpm, bun or yarn",
            path.display()
        );
    };
    let manager = Manager {
        name,
        source: path.to_owned(),
    };
    let Some(version) = version else {
        return Ok(manager);
    };
    semver::Version::parse(version).with_context(|| {
        format!("invalid packageManager version {version:?} in {}; use a semantic version (e.g. {name}@10.12.1)", path.display())
    })?;
    Ok(manager)
}

pub fn resolve(package: &Path) -> Result<Manager> {
    let manager = detect(package)?;
    which::which(manager.name)
        .with_context(|| format!("install {} and make it available on PATH", manager.name))?;
    Ok(manager)
}

fn detect(package: &Path) -> Result<Manager> {
    let Some(parent) = package.parent() else {
        bail!(
            "cannot determine the parent directory of {}; provide a path to package.json",
            package.display()
        );
    };
    for dir in parent.ancestors() {
        let Some(manager) = detect_in(dir, package)? else {
            if dir.join(".git").try_exists()? {
                break;
            }
            continue;
        };
        return Ok(manager);
    }
    bail!(
        "cannot detect package manager: set packageManager in {} (e.g. npm@10.0.0) or add an npm, pnpm, bun or yarn lockfile",
        package.display()
    )
}

fn detect_in(dir: &Path, package: &Path) -> Result<Option<Manager>> {
    let path = dir.join("package.json");
    if path == package || path.try_exists()? {
        let bytes = fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
        let json: Value = serde_json::from_slice(&bytes)
            .with_context(|| format!("invalid JSON in {}", path.display()))?;
        if path == package {
            let Some(build) = json["scripts"]["build"].as_str() else {
                bail!("define scripts.build as a string in {}", path.display());
            };
            ensure!(
                !build.trim().is_empty(),
                "define a nonempty scripts.build in {}",
                path.display()
            );
        }
        let Some(value) = json.get("packageManager") else {
            return lockfiles(dir, package);
        };
        return declaration(value, &path).map(Some);
    }
    lockfiles(dir, package)
}

fn lockfiles(dir: &Path, package: &Path) -> Result<Option<Manager>> {
    let mut found: Option<Manager> = None;
    for &(name, files) in MANAGERS {
        let Some(source) = files
            .iter()
            .map(|file| dir.join(file))
            .find(|p| p.is_file())
        else {
            continue;
        };
        let Some(previous) = found else {
            found = Some(Manager { name, source });
            continue;
        };
        bail!(
            "conflicting lockfiles: {} and {}; set packageManager in {}",
            previous.source.display(),
            source.display(),
            package.display()
        );
    }
    Ok(found)
}
