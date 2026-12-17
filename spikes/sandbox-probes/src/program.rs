//! The program way: `msb` run as a command.

use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};

use crate::home::{Home, redact};
use crate::process::{self, Output};
use crate::vm::{CHANNEL_PORT, CPUS, EXEC_LIMIT, IMAGE, MEMORY_MIB, Starter, USER, Vm, VmSpec};

const START_LIMIT: Duration = Duration::from_secs(120);
const START_TICK: Duration = Duration::from_millis(20);

pub struct Program {
    home: Home,
}

impl Program {
    pub const fn new(home: Home) -> Self {
        Self { home }
    }
}

struct ProgramVm {
    home: Home,
    name: String,
    /// `msb run` of an attached VM.
    runner: Mutex<Option<Child>>,
    destroyed: bool,
}

impl Starter for Program {
    fn start(&self, spec: &VmSpec) -> Result<Box<dyn Vm>> {
        let mut vm = ProgramVm {
            home: self.home.clone(),
            name: spec.name.clone(),
            runner: Mutex::new(None),
            destroyed: false,
        };
        if spec.detached {
            let mut command = msb(&self.home);
            command.args(["create", "--quiet"]);
            add_flags(&mut command, spec);
            process::run_ok(command.arg(IMAGE))?;
        } else {
            let mut command = msb(&self.home);
            command.args(["run", "--quiet", "--no-tty"]);
            let (stdin, main): (_, &[&str]) = if spec.ends_with_stdin {
                (Stdio::piped(), &["cat"])
            } else {
                command.arg("--no-stdin");
                (Stdio::null(), &["sleep", "infinity"])
            };
            add_flags(&mut command, spec);
            command.args([IMAGE, "--"]).args(main);
            // The child keeps its end of the pipe in `runner`.
            // It complains on its error output each time its VM is removed.
            let child = command
                .stdin(stdin)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            vm.runner = Mutex::new(Some(child));
            vm.wait_until_running()?;
        }
        Ok(Box::new(vm))
    }
}

impl ProgramVm {
    fn wait_until_running(&self) -> Result<()> {
        let started = Instant::now();
        while started.elapsed() < START_LIMIT {
            let listing = process::run_ok(msb(&self.home).args(["ls", "--running", "--quiet"]))?;
            if listing.stdout.lines().any(|line| line.trim() == self.name) {
                return Ok(());
            }
            thread::sleep(START_TICK);
        }
        bail!("the attached VM did not start in {START_LIMIT:?}")
    }

    fn remove(&mut self) -> Result<()> {
        self.destroyed = true;
        process::run_ok(msb(&self.home).args(["rm", "--force", "--quiet", &self.name]))?;
        let runner = self.runner.get_mut().ok().and_then(Option::take);
        if let Some(mut child) = runner {
            child.wait()?;
        }
        Ok(())
    }
}

impl Vm for ProgramVm {
    fn exec(&self, user: &str, argv: &[&str]) -> Result<Output> {
        let limit = format!("{}s", EXEC_LIMIT.as_secs());
        process::run(
            msb(&self.home)
                .args(["exec", "--no-stdin", "--quiet", "--timeout", &limit])
                .args(["--user", user, &self.name, "--"])
                .args(argv),
        )
    }

    fn pid(&self) -> Result<Option<u32>> {
        process::vm_pid(&self.home.msb(), &self.name)
    }

    fn destroy(mut self: Box<Self>) -> Result<()> {
        self.remove()
    }
}

impl Drop for ProgramVm {
    fn drop(&mut self) {
        if !self.destroyed
            && let Err(error) = self.remove()
        {
            let error = redact(&format!("{error:#}"));
            eprintln!("could not remove VM {}: {error}", self.name);
        }
    }
}

/// `msb` from `home`, with no `MSB_*` setting of the caller's shell.
pub fn msb(home: &Home) -> Command {
    let mut command = Command::new(home.msb());
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("MSB_") {
            command.env_remove(name);
        }
    }
    command
        .env("MSB_HOME", home.path())
        .env("MSB_PATH", home.msb())
        .env("MSB_LIBKRUNFW_PATH", home.libkrunfw());
    command
}

fn add_flags(command: &mut Command, spec: &VmSpec) {
    command
        .args(["--name", &spec.name, "--user", USER])
        .args(["--security", "restricted"])
        .args(["--cpus", &CPUS.to_string()])
        .args(["--memory", &format!("{MEMORY_MIB}M")])
        .args([
            "--max-duration",
            &format!("{}s", spec.max_duration.as_secs()),
        ])
        .arg("--vsock")
        .arg(format!("{}:{CHANNEL_PORT}", spec.socket.display()));
    if spec.network {
        command.args(["--net", "all"]);
    } else {
        command.arg("--no-net");
    }
    for mount in &spec.mounts {
        let mode = if mount.read_only { "ro" } else { "rw" };
        command
            .arg("--mount-dir")
            .arg(format!("{}:{}:{mode}", mount.host.display(), mount.guest));
    }
}
