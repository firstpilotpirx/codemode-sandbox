//! What the tests with a real source share.

mod built_example;

use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

use built_example::built_example;
use sources::{SourcesConfig, SourcesGateway};
use tempfile::TempDir;

/// Builds the test source of `examples/test_source.rs` and returns its path.
pub(crate) fn test_source() -> anyhow::Result<PathBuf> {
    built_example("sources", "test_source")
}

/// One entry of the settings that starts `program`.
pub(crate) fn source_entry(name: &str, program: &Path, more: &str) -> String {
    format!(
        "[[sources]]\nname = \"{name}\"\ncommand = ['{}']\n{more}\n",
        program.display()
    )
}

/// A component with its settings in a folder of its own.
#[derive(Debug)]
pub(crate) struct TestSources {
    folder: TempDir,
    pub(crate) gateway: SourcesGateway,
}

impl TestSources {
    pub(crate) fn new(settings: &str, variables: &[(&str, &str)]) -> anyhow::Result<Self> {
        let folder = tempfile::tempdir()?;
        let mut environment = BTreeMap::from([("PATH".to_owned(), env::var("PATH")?)]);
        for (name, value) in variables {
            environment.insert((*name).to_owned(), (*value).to_owned());
        }
        let settings_path = folder.path().join("settings.toml");
        let gateway = SourcesConfig {
            settings_path,
            environment,
        }
        .build();
        let sources = Self { folder, gateway };
        sources.write_settings(settings)?;
        Ok(sources)
    }

    pub(crate) fn write_settings(&self, settings: &str) -> anyhow::Result<()> {
        fs::write(self.folder.path().join("settings.toml"), settings)?;
        Ok(())
    }
}
