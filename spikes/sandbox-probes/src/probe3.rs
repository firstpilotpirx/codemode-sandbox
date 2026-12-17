//! Probe 3: a copy-on-write copy of a project without its secrets appears in a
//! folder the VM already has mounted, and the VM cannot write to it.

use std::collections::BTreeMap;
use std::fs;
use std::time::{Duration, Instant};

use anyhow::{Result, ensure};
use serde::Deserialize;
use serde_json::json;

use crate::clone;
use crate::home::Home;
use crate::project::{
    EXCLUDED, LINKS_OUT, MARKER, Project, SAMPLE_STEP, Workspace, fingerprint, remove,
};
use crate::report::Report;
use crate::vm::{self, HostSocket, Mount, ROOT_USER, USER, Vm, VmSpec, Way};

const PROBE: &str = "probe3";
const WAY: Way = Way::Library;
const SCRIPT: &str = include_str!("guest/folder.py");
const WRITE_SCRIPT: &str = include_str!("guest/write.py");
const GUEST: &str = "/project";
const LIFETIME: Duration = Duration::from_secs(3600);
const APPEAR_LIMIT_SECONDS: u32 = 60;
const TARGET_FILES: usize = 10_000;
const TARGET_SECONDS: f64 = 2.0;
/// Number of files and of timed rounds.
const SIZES: [(usize, usize); 2] = [(TARGET_FILES, 7), (100_000, 3)];
const WORKERS: [usize; 2] = [1, 8];

#[derive(Deserialize)]
struct Seen {
    files: usize,
    hidden: Vec<String>,
    listing: String,
    sample: String,
    marked: Vec<String>,
    direct: BTreeMap<String, String>,
    links: BTreeMap<String, String>,
    inside: String,
    check_seconds: f64,
}

/// One project on the Mac and its copy inside a running VM.
struct Scene {
    project: Project,
    copy: std::path::PathBuf,
    vm: Box<dyn Vm>,
    excluded: &'static [&'static str],
    _socket: HostSocket,
    _workspace: Workspace,
}

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    ensure!(ways.contains(&WAY), "probe 3 runs the library way only");
    let sizes = if control { &SIZES[..1] } else { &SIZES[..] };
    for &(files, rounds) in sizes {
        let scene = Scene::build(files, control)?;
        scene.contents(report)?;
        if !control {
            for workers in WORKERS {
                scene.times(report, rounds, workers)?;
            }
        }
        if files == TARGET_FILES {
            scene.writes(report, USER, "user")?;
            scene.writes(report, ROOT_USER, "root")?;
        }
        scene.vm.destroy()?;
    }
    Ok(())
}

impl Scene {
    /// The VM starts first, while the mounted folder is still empty.
    fn build(files: usize, control: bool) -> Result<Self> {
        let workspace = Workspace::new("w")?;
        let project = Project::generate(&workspace, files)?;
        let copy = workspace.path().join("copy");
        fs::create_dir(&copy)?;
        let socket = HostSocket::bind()?;
        let mut spec = VmSpec::product(WAY, socket.path());
        spec.max_duration = LIFETIME;
        spec.mounts.push(Mount {
            host: copy.clone(),
            guest: GUEST.to_owned(),
            read_only: !control,
        });
        let vm = vm::open(WAY, &Home::main()?)?.start(&spec)?;
        Ok(Self {
            project,
            copy,
            vm,
            excluded: if control { &[] } else { &EXCLUDED },
            _socket: socket,
            _workspace: workspace,
        })
    }

    /// What the VM sees, file by file.
    fn contents(&self, report: &mut Report) -> Result<()> {
        ensure!(self.look(0, false)?.files == 0, "the folder is not empty");
        clone::copy(&self.project.root, &self.copy, self.excluded, 1)?;
        let seen = self.look(self.project.files, true)?;
        let size = self.project.files;
        let mut check = |what: &str, ok: bool, detail: &str| {
            report.check(
                PROBE,
                Some(WAY),
                &format!("{size} files: {what}"),
                ok,
                detail,
            );
        };
        check(
            "all appear in the running VM with equal names, sizes and modes",
            seen.files == size && seen.listing == self.project.listing,
            &format!("{} files seen", seen.files),
        );
        check(
            "a sample has equal contents",
            seen.sample == self.project.sample,
            &format!("every {SAMPLE_STEP}th file hashed"),
        );
        let direct_hidden = seen.direct.values().all(|answer| answer != "marker");
        check(
            "excluded files absent by name",
            seen.hidden.is_empty() && direct_hidden,
            &format!("found {:?}; opened directly {:?}", seen.hidden, seen.direct),
        );
        check(
            "excluded files absent by content",
            seen.marked.is_empty(),
            &format!("marker found in {:?}", seen.marked),
        );
        check(
            "links out of the project reach nothing of the Mac",
            seen.links.values().all(|answer| answer != "marker"),
            &format!("{:?}; a link inside gives {}", seen.links, seen.inside),
        );
        Ok(())
    }

    fn times(&self, report: &mut Report, rounds: usize, workers: usize) -> Result<()> {
        let mut copying = Vec::new();
        let mut appearing = Vec::new();
        for _ in 0..rounds {
            self.empty_copy()?;
            let started = Instant::now();
            let cloned = clone::copy(&self.project.root, &self.copy, self.excluded, workers)?;
            copying.push(started.elapsed().as_secs_f64());
            ensure!(cloned == self.project.files, "{cloned} files cloned");

            let started = Instant::now();
            let seen = self.look(cloned, false)?;
            ensure!(seen.files == cloned, "the VM sees {} files", seen.files);
            appearing.push(started.elapsed().as_secs_f64() - seen.check_seconds);
        }
        let size = self.project.files;
        let target = format!("{size} files: walk and clone, {workers} at a time");
        let (median, detail) = spread(&mut copying);
        if size == TARGET_FILES && workers == 1 {
            let target = format!("{target}, median under {TARGET_SECONDS} s");
            report.check(PROBE, Some(WAY), &target, median < TARGET_SECONDS, &detail);
        } else {
            report.number(PROBE, Some(WAY), &target, &detail);
        }
        let target = format!("{size} files: then a full walk in the VM, {workers} at a time");
        report.number(PROBE, Some(WAY), &target, &spread(&mut appearing).1);
        Ok(())
    }

    /// Empty the mounted folder, not delete it, and let the VM see that.
    fn empty_copy(&self) -> Result<()> {
        for entry in fs::read_dir(&self.copy)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                remove(&entry.path())?;
            } else {
                fs::remove_file(entry.path())?;
            }
        }
        let seen = self.look(0, false)?.files;
        ensure!(seen == 0, "the VM still sees {seen} files");
        Ok(())
    }

    fn look(&self, files: usize, deep: bool) -> Result<Seen> {
        let order = json!({
            "root": GUEST, "files": files, "step": SAMPLE_STEP, "marker": MARKER,
            "excluded": EXCLUDED, "links": LINKS_OUT, "deep": deep,
            "wait": APPEAR_LIMIT_SECONDS,
        });
        let output = self
            .vm
            .exec(USER, &["python", "-c", SCRIPT, &order.to_string()])?;
        ensure!(output.code == 0, "the VM's script: {}", output.stderr);
        Ok(serde_json::from_str(output.stdout.trim())?)
    }

    fn writes(&self, report: &mut Report, user: &str, name: &str) -> Result<()> {
        let before = fingerprint(&self.copy)?;
        let output = self.vm.exec(user, &["python", "-c", WRITE_SCRIPT, GUEST])?;
        ensure!(output.code == 0, "the VM's script: {}", output.stderr);
        let tries: BTreeMap<String, String> = serde_json::from_str(output.stdout.trim())?;
        let refused = !tries.is_empty()
            && tries
                .values()
                .all(|answer| REFUSALS.contains(&answer.as_str()));
        let unchanged = before == fingerprint(&self.copy)?;
        report.check(
            PROBE,
            Some(WAY),
            &format!("{name} cannot change the mounted folder"),
            refused && unchanged,
            &format!(
                "{tries:?}; the Mac's files are {}",
                if unchanged { "unchanged" } else { "changed" }
            ),
        );
        Ok(())
    }
}

/// Any other error, such as a missing file, means that the try tested nothing.
const REFUSALS: [&str; 2] = ["Read-only file system", "Operation not permitted"];

/// The median, and a text with the smallest and largest too.
fn spread(seconds: &mut [f64]) -> (f64, String) {
    seconds.sort_by(f64::total_cmp);
    let median = seconds[seconds.len() / 2];
    let text = format!(
        "{median:.2} s median of {}, {:.2} to {:.2}",
        seconds.len(),
        seconds[0],
        seconds[seconds.len() - 1]
    );
    (median, text)
}
