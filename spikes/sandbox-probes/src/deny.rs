//! What `cargo deny` and `cargo metadata` say about one project and feature set.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::process;

pub const TARGET: &str = "aarch64-apple-darwin";

/// A Cargo project with the features to check.
pub struct Project {
    pub folder: PathBuf,
    pub features: &'static [&'static str],
}

/// One finding of `cargo deny`: `kind` is `license`, `advisory`, `duplicate` or
/// the tool's own code for anything else.
#[derive(Debug)]
pub struct Offender {
    pub kind: &'static str,
    pub krate: String,
    pub versions: Vec<String>,
    pub detail: String,
}

impl Project {
    /// `cargo` in the project's folder, where its `rust-toolchain.toml` rules.
    pub fn cargo(&self) -> Command {
        in_folder("cargo", &self.folder)
    }

    /// Every error `cargo deny` reports with the project's `deny.toml`.
    pub fn offenders(&self) -> Result<Vec<Offender>> {
        let output = process::run(
            self.cargo()
                .args(["deny", "--format", "json", "--target", TARGET])
                .args(self.features)
                .arg("check"),
        )?;
        let mut offenders = Vec::new();
        let mut finished = false;
        for line in output.stderr.lines() {
            let message: Value = serde_json::from_str(line)
                .with_context(|| format!("cargo deny said no JSON: {line}"))?;
            finished |= message["type"] == "summary";
            let fields = &message["fields"];
            if message["type"] == "diagnostic" && fields["severity"] == "error" {
                offenders.push(offender(fields)?);
            }
        }
        ensure!(finished, "cargo deny gave no summary");
        let clean = output.code == 0;
        ensure!(
            clean == offenders.is_empty(),
            "cargo deny exited with {} but reported {} errors",
            output.code,
            offenders.len()
        );
        offenders.sort_by(|one, other| one.krate.cmp(&other.krate));
        Ok(offenders)
    }

    pub fn graph(&self) -> Result<Graph> {
        let output = process::run_ok(
            self.cargo()
                .args(["metadata", "--format-version", "1", "--locked"])
                .args(["--filter-platform", TARGET])
                .args(self.features),
        )?;
        Graph::parse(&serde_json::from_str(&output.stdout)?)
    }
}

/// `cargo run` puts its own toolchain in the environment; the folder decides.
pub fn in_folder(program: &str, folder: &Path) -> Command {
    let mut command = Command::new(program);
    command.current_dir(folder).env_remove("RUSTUP_TOOLCHAIN");
    command
}

fn offender(fields: &Value) -> Result<Offender> {
    let code = fields["code"].as_str().unwrap_or("no code");
    let spans: Vec<&str> = fields["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|label| label["span"].as_str())
        .collect();
    let span = spans.first().copied().unwrap_or_default();
    let package = &fields["graphs"][0]["Krate"];
    let mut krate = package["name"].as_str().unwrap_or_default().to_owned();
    let mut versions: Vec<String> = package["version"]
        .as_str()
        .map(str::to_owned)
        .into_iter()
        .collect();
    let (kind, detail) = match code {
        "rejected" => ("license", span.to_owned()),
        "duplicate" => {
            // One line per version: `name version source`.
            let entries = span.lines().map(|line| line.split(' '));
            versions = entries
                .filter_map(|mut words| words.nth(1))
                .map(str::to_owned)
                .collect();
            ("duplicate", String::new())
        }
        _ if fields["advisory"].is_object() => {
            let id = fields["advisory"]["id"].as_str().unwrap_or("no id");
            ("advisory", format!("{id}, {code}"))
        }
        _ => ("other", format!("{code}: {}", fields["message"])),
    };
    if krate.is_empty() {
        span.split(' ')
            .next()
            .unwrap_or_default()
            .clone_into(&mut krate);
    }
    ensure!(
        !krate.is_empty() && (kind == "other" || !versions.is_empty()),
        "cannot read a finding of cargo deny: {fields}"
    );
    Ok(Offender {
        kind,
        krate,
        versions,
        detail,
    })
}

type PackageKey = (String, String);

/// The packages that each direct dependency of the project brings.
pub struct Graph {
    brought: BTreeMap<String, BTreeSet<PackageKey>>,
}

impl Graph {
    fn parse(metadata: &Value) -> Result<Self> {
        let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
        let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        let packages: BTreeMap<String, PackageKey> = list(&metadata["packages"])
            .iter()
            .map(|package| {
                let key = (text(&package["name"]), text(&package["version"]));
                (text(&package["id"]), key)
            })
            .collect();
        let needs: BTreeMap<String, Vec<String>> = list(&metadata["resolve"]["nodes"])
            .iter()
            .map(|node| {
                let ids = list(&node["dependencies"]).iter().map(text).collect();
                (text(&node["id"]), ids)
            })
            .collect();
        let root = text(&metadata["resolve"]["root"]);
        let mut brought = BTreeMap::new();
        for direct in needs.get(&root).context("no root package")? {
            let mut seen = BTreeSet::new();
            let mut open = vec![direct.clone()];
            while let Some(id) = open.pop() {
                if seen.insert(id.clone()) {
                    open.extend(needs.get(&id).cloned().unwrap_or_default());
                }
            }
            let keys = seen.iter().filter_map(|id| packages.get(id).cloned());
            let (name, _) = packages.get(direct).context("unknown package")?;
            brought.insert(name.clone(), keys.collect());
        }
        Ok(Self { brought })
    }

    /// All packages but the project itself.
    pub fn count(&self) -> usize {
        self.brought
            .values()
            .flatten()
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// The direct dependencies that need this version of a crate.
    pub fn brought_by(&self, krate: &str, version: &str) -> Vec<&str> {
        let key = (krate.to_owned(), version.to_owned());
        self.brought
            .iter()
            .filter(|(_, packages)| packages.contains(&key))
            .map(|(direct, _)| direct.as_str())
            .collect()
    }
}
