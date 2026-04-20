/// Cria package manager.
/// Resolves, downloads, and manages project dependencies.
///
/// Registry format: similar to crates.io / npm.
/// Packages stored in ~/.cria/registry/<name>/<version>/

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf};

fn main() {
    println!("cria-pkg is invoked through the `cria pkg` CLI command.");
}

// ── Manifest types ────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct Manifest {
    pub package: PackageMeta,
    #[serde(default)]
    pub dependencies: HashMap<String, DepSpec>,
    #[serde(default)]
    pub dev_dependencies: HashMap<String, DepSpec>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PackageMeta {
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub description: Option<String>,
    pub license: Option<String>,
    pub edition: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum DepSpec {
    Version(String),
    Detail { version: String, features: Option<Vec<String>>, path: Option<PathBuf> },
}

impl DepSpec {
    pub fn version(&self) -> &str {
        match self {
            DepSpec::Version(v) => v,
            DepSpec::Detail { version, .. } => version,
        }
    }
}

// ── Lockfile ──────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Lockfile {
    pub version: u32,
    pub packages: Vec<LockedPackage>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LockedPackage {
    pub name: String,
    pub version: String,
    pub checksum: String,
    pub dependencies: Vec<String>,
}

// ── Resolver ──────────────────────────────────────────────────────────────────

pub struct Resolver {
    pub cache_dir: PathBuf,
}

impl Resolver {
    pub fn new() -> Self {
        let cache_dir = dirs_home().join(".cria").join("registry");
        Self { cache_dir }
    }

    pub fn resolve(&self, manifest: &Manifest) -> anyhow::Result<Lockfile> {
        // Full implementation:
        // 1. Fetch index from registry (https://pkg.crialang.org/index)
        // 2. Build dependency graph
        // 3. Run SAT solver / PubGrub algorithm to find compatible versions
        // 4. Download missing packages
        // 5. Write lockfile
        let mut lock = Lockfile { version: 1, packages: Vec::new() };
        for (name, spec) in &manifest.dependencies {
            lock.packages.push(LockedPackage {
                name: name.clone(),
                version: spec.version().to_string(),
                checksum: "sha256:<not-yet-downloaded>".into(),
                dependencies: Vec::new(),
            });
        }
        Ok(lock)
    }

    pub fn download(&self, pkg: &LockedPackage) -> anyhow::Result<PathBuf> {
        let pkg_dir = self.cache_dir.join(&pkg.name).join(&pkg.version);
        if pkg_dir.exists() { return Ok(pkg_dir); }
        // Full implementation: HTTP download from registry + verify checksum
        anyhow::bail!("download not implemented in stub")
    }
}

fn dirs_home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
