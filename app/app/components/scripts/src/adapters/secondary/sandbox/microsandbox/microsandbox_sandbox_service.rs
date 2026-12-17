//! The port to the sandboxes, over the library.

use std::fmt::{self, Debug, Formatter};
use std::fs;
use std::io;
use std::time::Duration;

use ::microsandbox::sandbox::{DestroyOptions, PullPolicy, SandboxBuilder};
use ::microsandbox::{
    Context as _, LocalContext, MicrosandboxError, MicrosandboxResult, Sandbox, Sandboxes,
};
use async_trait::async_trait;

use crate::adapters::secondary::runtime::home_folder::HomeFolder;
use crate::adapters::secondary::sandbox::microsandbox::image_progress::report;
use crate::adapters::secondary::sandbox::microsandbox::live_sandboxes::{
    LiveSandbox, LiveSandboxes,
};
use crate::adapters::secondary::sandbox::microsandbox::script_run::ScriptRun;
use crate::adapters::secondary::sandbox::microsandbox::slot_lock::{SlotLock, used_slots};
use crate::adapters::secondary::sandbox::microsandbox::vm_recipe::recipe;
use crate::core::application::port_errors::SandboxError;
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::application::sandbox_service::SandboxService;
use crate::core::application::script_value_object::ScriptValueObject;
use crate::core::domain::sandbox_value_object::{SandboxSpecValueObject, SandboxValueObject};
use crate::core::domain::script_result_value_object::ScriptResultValueObject;

/// A VM is killed, not asked to end; this is how long its death may take.
const DEATH: DestroyOptions = DestroyOptions {
    force: true,
    timeout: Duration::from_secs(5),
};

/// Runs each script in a microVM of its own.
pub struct MicrosandboxSandboxService {
    folder: HomeFolder,
    image: String,
    library: Sandboxes,
    live: LiveSandboxes,
}

/// A slot and the VM that will stand in it.
struct Place {
    slot: SlotLock,
    sandbox: SandboxValueObject,
}

impl MicrosandboxSandboxService {
    /// `image` names the image with its digest.
    ///
    /// # Errors
    /// The library refuses its folder.
    pub fn new(folder: HomeFolder, image: String) -> Result<Self, SandboxError> {
        let home = folder.runtime();
        let library = LocalContext::builder()
            .config_path(home.join("config.json"))
            .home(home)
            .build()?
            .sandboxes();
        Ok(Self {
            folder,
            image,
            library,
            live: LiveSandboxes::default(),
        })
    }

    /// Takes a slot and removes what a killed program left in it.
    async fn take_place(&self) -> Result<Place, SandboxError> {
        let slot = self.take_slot()?;
        let sandbox = self.sandbox_in(slot.number());
        self.clear(&sandbox).await?;
        Ok(Place { slot, sandbox })
    }

    fn take_slot(&self) -> Result<SlotLock, SandboxError> {
        self.live.require_open()?;
        Ok(SlotLock::take_lowest(&self.folder)?)
    }

    fn sandbox_in(&self, slot: u32) -> SandboxValueObject {
        SandboxValueObject {
            slot,
            socket_path: self.folder.socket(slot).display().to_string(),
        }
    }

    fn recipe(&self, place: &Place, spec: SandboxSpecValueObject) -> SandboxBuilder {
        recipe(&self.library, &self.image, &place.sandbox, spec)
    }

    /// Counts the new VM among the live ones, unless the program ends.
    async fn keep(
        &self,
        place: Place,
        created: MicrosandboxResult<Sandbox>,
    ) -> Result<SandboxValueObject, SandboxError> {
        let vm = created?;
        let slot = place.slot;
        if let Some(late) = self.live.add(LiveSandbox { vm, slot }) {
            end(late).await;
            return Err(SandboxError::Closed);
        }
        Ok(place.sandbox)
    }

    /// Removes the VM and the socket of a slot this program has.
    async fn clear(&self, sandbox: &SandboxValueObject) -> Result<(), SandboxError> {
        remove_file(&sandbox.socket_path)?;
        let removed = self.remove_vm(&sandbox.name()).await;
        Ok(removed.or_else(allow_missing)?)
    }

    async fn remove_vm(&self, name: &str) -> MicrosandboxResult<()> {
        self.library.get(name).await?.destroy_with(DEATH).await
    }

    /// Clears the slot unless a running program has it.
    async fn clear_if_abandoned(&self, slot: u32) -> Result<(), SandboxError> {
        let Some(_lock) = SlotLock::try_take(&self.folder, slot)? else {
            return Ok(());
        };
        self.clear(&self.sandbox_in(slot)).await
    }

    async fn clear_abandoned(&self, slots: Vec<u32>) -> Result<(), SandboxError> {
        for slot in slots {
            self.clear_if_abandoned(slot).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl SandboxService for MicrosandboxSandboxService {
    async fn create(
        &self,
        spec: SandboxSpecValueObject,
    ) -> Result<SandboxValueObject, SandboxError> {
        let place = self.take_place().await?;
        let recipe = self.recipe(&place, spec).pull_policy(PullPolicy::Never);
        let created = recipe.create().await;
        self.keep(place, created).await
    }

    async fn create_with_fetch(
        &self,
        spec: SandboxSpecValueObject,
        progress: &dyn PreparationProgressService,
    ) -> Result<SandboxValueObject, SandboxError> {
        let place = self.take_place().await?;
        let recipe = self.recipe(&place, spec).pull_policy(PullPolicy::IfMissing);
        let created = fetch_and_create(recipe, progress).await;
        self.keep(place, created).await
    }

    async fn run(
        &self,
        sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<ScriptResultValueObject, SandboxError> {
        let vm = self.live.vm(sandbox.slot).ok_or(SandboxError::Closed)?;
        ScriptRun::new(script).run(&vm).await
    }

    async fn destroy(&self, sandbox: &SandboxValueObject) {
        if let Some(live) = self.live.remove(sandbox.slot) {
            end(live).await;
        }
    }

    async fn remove_left_over(&self) -> Result<(), SandboxError> {
        self.clear_abandoned(used_slots(&self.folder)?).await
    }

    async fn close(&self) {
        for live in self.live.close() {
            end(live).await;
        }
    }
}

impl Debug for MicrosandboxSandboxService {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MicrosandboxSandboxService")
            .field("folder", &self.folder)
            .field("image", &self.image)
            .finish_non_exhaustive()
    }
}

async fn fetch_and_create(
    recipe: SandboxBuilder,
    progress: &dyn PreparationProgressService,
) -> MicrosandboxResult<Sandbox> {
    let (news, creation) = recipe.create_with_pull_progress()?;
    report(news, progress).await;
    creation.await.map_err(io::Error::from)?
}

/// Kills the VM, then frees its slot.
async fn end(live: LiveSandbox) {
    if let Err(error) = live.vm.destroy_with(DEATH).await.or_else(allow_missing) {
        log::warn!("the VM in slot {} stays: {error}", live.slot.number());
    }
}

fn allow_missing(error: MicrosandboxError) -> MicrosandboxResult<()> {
    if matches!(error, MicrosandboxError::SandboxNotFound(_)) {
        return Ok(());
    }
    Err(error)
}

fn remove_file(path: &str) -> io::Result<()> {
    if fs::exists(path)? {
        return fs::remove_file(path);
    }
    Ok(())
}

#[cfg(test)]
#[path = "microsandbox_sandbox_service_test.rs"]
mod microsandbox_sandbox_service_test;
