//! Probe 4: why covering a secret file inside the VM does not hide it. PASS
//! means the expected leak was seen.

use std::fs;

use anyhow::{Context, Result, ensure};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::home::Home;
use crate::project::{MARKER, Workspace};
use crate::report::Report;
use crate::vm::{self, HostSocket, Mount, ROOT_USER, USER, Vm, VmSpec, Way};

const PROBE: &str = "probe4";
const WAY: Way = Way::Library;
const SCRIPT: &str = include_str!("guest/cover.py");
const COVERED: &str = "/project/.env";
const READABLE: &str = "readable";
/// Other ways to the same file, and what each is.
const DETOURS: [(&str, &str); 4] = [
    ("/project/.ENV", "other letter case .ENV"),
    ("/project/.Env", "other letter case .Env"),
    ("/project/mac-link.txt", "hard link made on the Mac"),
    (VM_LINK, "hard link made in the VM through .ENV"),
];
const VM_LINK: &str = "/project/vm-link.txt";

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    ensure!(ways.contains(&WAY), "probe 4 runs the library way only");
    let workspace = Workspace::new("c")?;
    let project = workspace.path().join("project");
    fs::create_dir(&project)?;
    fs::write(project.join(".env"), format!("{MARKER}\n"))?;
    fs::hard_link(project.join(".env"), project.join("mac-link.txt"))?;
    let empty = workspace.path().join("empty");
    fs::write(&empty, "")?;

    let socket = HostSocket::bind()?;
    let mut spec = VmSpec::product(WAY, socket.path());
    spec.mounts.push(Mount {
        host: project,
        guest: "/project".to_owned(),
        read_only: false,
    });
    if !control {
        spec.mounts.push(Mount {
            host: empty,
            guest: COVERED.to_owned(),
            read_only: true,
        });
    }
    let vm = vm::open(WAY, &Home::main()?)?.start(&spec)?;

    if control {
        let order = json!({"action": "cover", "path": COVERED});
        let answer: String = ask(&*vm, ROOT_USER, &order)?;
        let target = "root covers .env with mount(2) in the VM";
        report.number(PROBE, Some(WAY), target, &answer);
    }
    let order = json!({"action": "link", "path": DETOURS[0].0, "to": VM_LINK});
    let linked: String = ask(&*vm, USER, &order)?;

    let mut paths = vec![COVERED];
    paths.extend(DETOURS.iter().map(|(path, _)| *path));
    let order = json!({"action": "read", "marker": MARKER, "paths": paths});
    let answers: Vec<String> = ask(&*vm, USER, &order)?;
    let (covered, detours) = answers.split_first().context("no answer")?;
    let target = "covered .env shows nothing by its own name";
    report.check(PROBE, Some(WAY), target, covered != READABLE, covered);
    for ((path, what), answer) in DETOURS.iter().zip(detours) {
        let detail = if *path == VM_LINK {
            format!("{answer}; making the link: {linked}")
        } else {
            answer.clone()
        };
        if control {
            let target = format!("nothing covered, {what}");
            report.number(PROBE, Some(WAY), &target, &detail);
        } else {
            let target = format!("expected leak past the cover, {what}");
            report.check(PROBE, Some(WAY), &target, answer == READABLE, &detail);
        }
    }
    vm.destroy()
}

fn ask<T: DeserializeOwned>(vm: &dyn Vm, user: &str, order: &Value) -> Result<T> {
    let output = vm.exec(user, &["python", "-c", SCRIPT, &order.to_string()])?;
    ensure!(output.code == 0, "the VM's script: {}", output.stderr);
    Ok(serde_json::from_str(output.stdout.trim())?)
}
