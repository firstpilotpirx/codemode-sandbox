//! The output of `setup`, word for word as in the agreed mock.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use scripts::{
    ErrorTailValueObject, PreparationProgressService, PreparationStepEnum, PrepareRuntimeUseCase,
    PrintedOutputValueObject, RuntimeFilesError, RuntimeService, RuntimeVersionsValueObject,
    SandboxError, SandboxService, SandboxSpecValueObject, SandboxValueObject, ScriptEndingEnum,
    ScriptResultValueObject, ScriptValueObject, SetupCommand, SetupScreen, TerminalStyle,
};

const FIRST: &str = include_str!("expected/setup_first.txt");
const CHANGED: &str = include_str!("expected/setup_changed_file.txt");
const PLAIN: TerminalStyle = TerminalStyle {
    is_colored: false,
    is_live: false,
};
const COLORED: TerminalStyle = TerminalStyle {
    is_colored: true,
    is_live: false,
};

/// A Mac on which every step works, unless the server delivers a changed file.
#[derive(Default)]
struct Mac {
    is_prepared: bool,
    has_changed_file: bool,
}

#[async_trait]
impl RuntimeService for Mac {
    async fn is_ready(&self) -> bool {
        self.is_prepared
    }

    fn versions(&self) -> RuntimeVersionsValueObject {
        RuntimeVersionsValueObject {
            runtime: "microsandbox 0.8.5".to_owned(),
            image: "Python 3.14.11".to_owned(),
        }
    }

    async fn install(
        &self,
        _progress: &dyn PreparationProgressService,
    ) -> Result<(), RuntimeFilesError> {
        if self.has_changed_file {
            return Err(RuntimeFilesError::UnknownFile {
                file: "microsandbox-darwin-aarch64.tar.gz".to_owned(),
                expected: "5dc0644162ea8793f9e6".to_owned(),
                got: "91be0c77d2f3aaaabbbb".to_owned(),
            });
        }
        Ok(())
    }

    async fn mark_ready(&self) -> Result<(), RuntimeFilesError> {
        Ok(())
    }
}

#[async_trait]
impl SandboxService for Mac {
    async fn create(
        &self,
        _spec: SandboxSpecValueObject,
    ) -> Result<SandboxValueObject, SandboxError> {
        Err(SandboxError::Closed)
    }

    async fn create_with_fetch(
        &self,
        _spec: SandboxSpecValueObject,
        progress: &dyn PreparationProgressService,
    ) -> Result<SandboxValueObject, SandboxError> {
        progress.fetched(PreparationStepEnum::PythonImage, 1, None);
        Ok(SandboxValueObject {
            slot: 1,
            socket_path: String::new(),
        })
    }

    async fn run(
        &self,
        _sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<ScriptResultValueObject, SandboxError> {
        Ok(ScriptResultValueObject {
            ending: ScriptEndingEnum::Ended { exit_code: 0 },
            printed: PrintedOutputValueObject::new(script.result_bytes),
            error_tail: ErrorTailValueObject::default(),
        })
    }

    async fn destroy(&self, _sandbox: &SandboxValueObject) {}

    async fn remove_left_over(&self) -> Result<(), SandboxError> {
        Ok(())
    }

    async fn close(&self) {}
}

#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

async fn run(mac: Mac, style: TerminalStyle) -> anyhow::Result<(bool, String)> {
    let mac = Arc::new(mac);
    let output = Output::default();
    let screen = Arc::new(SetupScreen::new(Box::new(output.clone()), style));
    let use_case = PrepareRuntimeUseCase::new(mac.clone(), mac, screen.clone());
    let settings_path = "~/.codemode-sandbox/settings.toml".to_owned();
    let is_ready = SetupCommand::new(use_case, screen, settings_path)
        .execute()
        .await;
    let written = output
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    Ok((is_ready, String::from_utf8(written)?))
}

#[tokio::test]
async fn the_first_preparation_shows_each_step_and_what_comes_next() {
    let outcome = run(Mac::default(), PLAIN).await.unwrap();

    assert_eq!(outcome, (true, FIRST.to_owned()));
}

#[tokio::test]
async fn preparing_again_is_one_line() {
    let mac = Mac {
        is_prepared: true,
        ..Mac::default()
    };

    let outcome = run(mac, PLAIN).await.unwrap();

    let text = "✓ Everything is already there, nothing downloaded\n".to_owned();
    assert_eq!(outcome, (true, text));
}

#[tokio::test]
async fn a_changed_file_fails_with_its_name_and_both_hashes() {
    let mac = Mac {
        has_changed_file: true,
        ..Mac::default()
    };

    let outcome = run(mac, PLAIN).await.unwrap();

    assert_eq!(outcome, (false, CHANGED.to_owned()));
}

#[tokio::test]
async fn a_terminal_gets_the_marks_and_the_path_in_color() {
    let (_, good) = run(Mac::default(), COLORED).await.unwrap();
    let changed = Mac {
        has_changed_file: true,
        ..Mac::default()
    };
    let (_, bad) = run(changed, COLORED).await.unwrap();

    assert!(
        good.starts_with("\u{1b}[32m✓\u{1b}[39m VM runtime     microsandbox"),
        "{good}"
    );
    assert!(
        good.contains("in \u{1b}[36m~/.codemode-sandbox/settings.toml\u{1b}[39m\n"),
        "{good}"
    );
    assert!(
        bad.starts_with("\u{1b}[31m✗\u{1b}[39m VM runtime     microsandbox"),
        "{bad}"
    );
}
