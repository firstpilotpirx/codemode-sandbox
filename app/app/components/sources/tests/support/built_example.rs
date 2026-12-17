//! Builds an example program of a component for the tests that start it.

use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, ensure};

/// Builds the example `name` of `package` beside the running test and returns its path.
pub(crate) fn built_example(package: &str, name: &str) -> anyhow::Result<PathBuf> {
    let test = env::current_exe()?;
    let profile = test
        .parent()
        .and_then(Path::parent)
        .context("the test runs outside a target folder")?;
    let target = profile
        .parent()
        .context("the profile has no target folder")?;
    let built = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--locked", "--offline"])
        .args(["--package", package, "--example", name, "--target-dir"])
        .arg(target)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()?;
    ensure!(built.success(), "the example {name} does not build");
    Ok(profile.join("examples").join(name))
}
