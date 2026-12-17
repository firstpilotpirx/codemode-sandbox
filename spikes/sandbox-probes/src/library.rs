//! The library way: the `microsandbox` crate inside this program.

use std::sync::Arc;

use anyhow::{Context, Result};
use microsandbox::sandbox::SecurityProfile;
use microsandbox::{Context as _, LocalContext, NetworkPolicy, Sandbox, Sandboxes};
use tokio::runtime::Runtime;

use crate::home::Home;
use crate::process::{self, Output};
use crate::vm::{CHANNEL_PORT, CPUS, EXEC_LIMIT, IMAGE, MEMORY_MIB, Starter, USER, Vm, VmSpec};

pub struct Library {
    home: Home,
    sandboxes: Sandboxes,
    runtime: Arc<Runtime>,
}

impl Library {
    /// The context names its folder itself, so one process can use several homes.
    pub fn new(home: &Home) -> Result<Self> {
        let context = LocalContext::builder()
            .config_path(home.path().join("config.json"))
            .home(home.path())
            .build()?;
        Ok(Self {
            home: home.clone(),
            sandboxes: context.sandboxes(),
            runtime: Arc::new(Runtime::new()?),
        })
    }
}

struct LibraryVm {
    home: Home,
    sandbox: Sandbox,
    runtime: Arc<Runtime>,
}

impl Starter for Library {
    fn start(&self, spec: &VmSpec) -> Result<Box<dyn Vm>> {
        let mut builder = self
            .sandboxes
            .builder(&spec.name)
            .image(IMAGE)
            .user(USER)
            .security(SecurityProfile::Restricted)
            .cpus(CPUS)
            .memory(MEMORY_MIB)
            .vsock(&spec.socket, CHANNEL_PORT)
            .ephemeral(true)
            .max_duration(spec.max_duration);
        builder = if spec.network {
            builder.network(|network| network.policy(NetworkPolicy::allow_all()))
        } else {
            builder.disable_network()
        };
        for mount in &spec.mounts {
            builder = builder.volume(&mount.guest, |volume| {
                let volume = volume.bind(&mount.host);
                if mount.read_only {
                    volume.readonly()
                } else {
                    volume
                }
            });
        }
        let sandbox = self.runtime.block_on(async {
            if spec.detached {
                builder.create_detached().await
            } else {
                builder.create().await
            }
        })?;
        Ok(Box::new(LibraryVm {
            home: self.home.clone(),
            sandbox,
            runtime: Arc::clone(&self.runtime),
        }))
    }
}

impl Vm for LibraryVm {
    fn exec(&self, user: &str, argv: &[&str]) -> Result<Output> {
        let (program, arguments) = argv.split_first().context("empty command")?;
        let output = self
            .runtime
            .block_on(self.sandbox.exec_with(*program, |options| {
                options
                    .args(arguments.iter().copied())
                    .user(user)
                    .timeout(EXEC_LIMIT)
            }))?;
        Ok(Output {
            code: output.status().code,
            stdout: String::from_utf8_lossy(output.stdout_bytes()).into_owned(),
            stderr: output.stderr()?,
        })
    }

    fn pid(&self) -> Result<Option<u32>> {
        process::vm_pid(&self.home.msb(), self.sandbox.name())
    }

    fn destroy(self: Box<Self>) -> Result<()> {
        Ok(self.runtime.block_on(self.sandbox.destroy())?)
    }
}
