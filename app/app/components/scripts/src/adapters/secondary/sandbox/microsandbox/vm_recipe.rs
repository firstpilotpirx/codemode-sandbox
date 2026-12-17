//! What every VM is made of.

use std::path::Path;

use ::microsandbox::Sandboxes;
use ::microsandbox::sandbox::{PatchBuilder, SandboxBuilder, SecurityProfile};

use crate::core::domain::sandbox_value_object::{SandboxSpecValueObject, SandboxValueObject};

const SDK: &str = "/codemode/sdk.py";
pub(crate) const RUNNER: &str = "/codemode/runner.py";
/// The one folder a script needs; everybody may write there.
pub(crate) const WORK_FOLDER: &str = "/tmp";
const SDK_TEXT: &str = include_str!("../../../../guest/sdk.py");
const RUNNER_TEXT: &str = include_str!("../../../../guest/runner.py");
const READ_ONLY: u32 = 0o444;
/// No user of the image, and no right beyond its own files.
const USER: &str = "1000:1000";
const CPUS: u8 = 1;
const MEMORY_MIB: u32 = 512;
/// The port of the channel inside the VM.
const CHANNEL_PORT: u32 = 5000;

/// A VM without a network that ends with this program.
pub(crate) fn recipe(
    library: &Sandboxes,
    image: &str,
    sandbox: &SandboxValueObject,
    spec: SandboxSpecValueObject,
) -> SandboxBuilder {
    library
        .builder(sandbox.name())
        .image(image)
        .user(USER)
        .security(SecurityProfile::Restricted)
        .cpus(CPUS)
        .memory(MEMORY_MIB)
        .workdir(WORK_FOLDER)
        .disable_network()
        .vsock(Path::new(&sandbox.socket_path), CHANNEL_PORT)
        .patch(with_guest_files)
        .ephemeral(true)
        .max_duration(spec.max_duration())
}

fn with_guest_files(files: PatchBuilder) -> PatchBuilder {
    files.text(SDK, SDK_TEXT, Some(READ_ONLY), false).text(
        RUNNER,
        RUNNER_TEXT,
        Some(READ_ONLY),
        false,
    )
}

#[cfg(test)]
#[path = "vm_recipe_test.rs"]
mod vm_recipe_test;
