//! Starts and ends `serve` of the built program, in a home folder of its own.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Output, Stdio};
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tempfile::TempDir;

const GREETING: &str = concat!(
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","#,
    r#""capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#,
    "\n"
);
const UNKNOWN_ENTRY: &str = "[limits]\ntimeout_secs = 5\n";
const UNKNOWN_ENTRY_TEXT: &str = concat!(
    "error: ~/.codemode-sandbox/settings.toml, line 2: unknown entry `timeout_secs`\n",
    "  known here: timeout_seconds, max_timeout_seconds, result_bytes\n"
);
const KEY_IN_SETTINGS: &str = "\
[limits]
timeout_seconds = 5

[[sources]]
name = \"github\"
command = [\"github-mcp-server\"]
[sources.env]
GITHUB_TOKEN = \"hidden-value\"
";
const KEY_IN_SETTINGS_TEXT: &str = concat!(
    "error: ~/.codemode-sandbox/settings.toml, line 8: `GITHUB_TOKEN` looks like a key\n",
    "  Keys do not belong in this file. Name the variable that holds it:\n",
    "  env_from = { GITHUB_TOKEN = \"GITHUB_TOKEN\" }\n"
);
const TRIES: u32 = 200;
const BETWEEN_TRIES: Duration = Duration::from_millis(50);

/// The home folder of a user who has nothing yet. Short, since a socket path has at most 104 bytes.
struct UserHome(TempDir);

impl UserHome {
    fn new() -> Result<Self> {
        Ok(Self(tempfile::tempdir_in("/tmp")?))
    }

    fn folder(&self) -> PathBuf {
        self.0.path().join(".codemode-sandbox")
    }

    fn with_settings(settings: &str) -> Result<Self> {
        let home = Self::new()?;
        fs::create_dir(home.folder())?;
        fs::write(home.folder().join("settings.toml"), settings)?;
        Ok(home)
    }

    fn serve(&self) -> Command {
        let mut serve = Command::new(env!("CARGO_BIN_EXE_codemode-sandbox"));
        serve
            .arg("serve")
            .env("HOME", self.0.path())
            .env("CODEMODE_SANDBOX_HOME", self.folder())
            .env_remove("FORCE_COLOR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        serve
    }
}

/// A server that has answered the agent's greeting.
struct Serving {
    program: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Serving {
    fn start(home: &UserHome) -> Result<Self> {
        let mut program = home.serve().spawn()?;
        let mut input = program.stdin.take().context("no input")?;
        let mut output = BufReader::new(program.stdout.take().context("no output")?);
        input.write_all(GREETING.as_bytes())?;
        let mut answer = String::new();
        output.read_line(&mut answer)?;
        anyhow::ensure!(answer.contains("codemode-sandbox"), "answered {answer:?}");
        Ok(Self {
            program,
            input: Some(input),
            output,
        })
    }

    fn signal(&self, name: &str) -> Result<()> {
        let sent = Command::new("/bin/kill")
            .args([name, &self.program.id().to_string()])
            .status()?;
        anyhow::ensure!(sent.success(), "no signal was sent");
        Ok(())
    }

    /// How the program ended and what it still wrote.
    fn end(mut self) -> Result<(ExitStatus, String)> {
        for _ in 0..TRIES {
            if let Some(status) = self.program.try_wait()? {
                let mut rest = String::new();
                self.output.read_to_string(&mut rest)?;
                return Ok((status, rest));
            }
            sleep(BETWEEN_TRIES);
        }
        self.program.kill()?;
        self.program.wait()?;
        bail!("the program does not end")
    }
}

fn refused(settings: &str) -> Result<Output> {
    let home = UserHome::with_settings(settings)?;
    let mut serve = home.serve();
    Ok(serve.stdin(Stdio::null()).stderr(Stdio::piped()).output()?)
}

#[test]
fn an_unknown_entry_stops_it_at_the_start() {
    let output = refused(UNKNOWN_ENTRY).unwrap();

    assert_eq!(String::from_utf8_lossy(&output.stderr), UNKNOWN_ENTRY_TEXT);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
}

#[test]
fn a_key_in_the_settings_stops_it_without_repeating_the_value() {
    let output = refused(KEY_IN_SETTINGS).unwrap();

    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        KEY_IN_SETTINGS_TEXT
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
}

#[test]
fn a_closed_input_ends_it() {
    let home = UserHome::new().unwrap();
    let mut serving = Serving::start(&home).unwrap();

    serving.input = None;

    let (status, rest) = serving.end().unwrap();
    assert!(status.success(), "{status}");
    assert_eq!(rest, "");
}

#[test]
fn both_signals_end_it_while_its_input_is_open() {
    for signal in ["-TERM", "-INT"] {
        let home = UserHome::new().unwrap();
        let serving = Serving::start(&home).unwrap();

        serving.signal(signal).unwrap();

        let (status, rest) = serving.end().unwrap();
        assert!(status.success(), "{signal}: {status}");
        assert_eq!(rest, "");
    }
}
