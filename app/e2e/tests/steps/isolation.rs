use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use serde_json::Value;

use crate::E2eWorld;
use crate::support::mac;

/// Succeeds where the network is on: the integration test of the sandbox proves it.
const CONNECT: &str = "\
import socket
socket.create_connection(('1.1.1.1', 443), timeout=10).close()
print('connected')
";
/// Asks the source whether it holds the key.
const SOURCE_HAS_KEY: &str = "\
name = 'GITHUB_PERSONAL_ACCESS_TOKEN'
print(sdk.github.environment(name=name, value='KEY')['holds_value'])
";
/// Gets the key backwards, so that its own text is no find, and plants it in a file and in
/// another process to prove the search.
const SEARCH_KEY: &str = "\
import os, subprocess
key = ''.join(reversed('YEK')).encode()
sdk.github.echo(text='the source runs')
with open('/tmp/planted', 'wb') as planted:
    planted.write(key)
child = subprocess.Popen(['sleep', '60'], env={'PATH': os.environ['PATH'], 'PLANTED': key})
found = [name.decode() for name, value in os.environb.items() if key in name + value]
places = []
for process in filter(str.isdigit, os.listdir('/proc')):
    places += [f'/proc/{process}/environ', f'/proc/{process}/cmdline']
for folder, folders, names in os.walk('/'):
    if folder == '/':
        folders[:] = [name for name in folders if name not in ('proc', 'sys', 'dev')]
    places += [os.path.join(folder, name) for name in names]
read = 0
for place in places:
    if not os.path.isfile(place):
        continue
    try:
        with open(place, 'rb') as file:
            text = file.read()
    except OSError:
        continue
    read += 1
    if key in text:
        found.append(place.replace(str(child.pid), 'child'))
child.kill()
print(found, read > 1000)
";
const WRITE_FILE: &str = "\
open('/tmp/left', 'w').close()
import os
print(os.path.exists('/tmp/left'))
";
const LOOK_FOR_FILE: &str = "\
import os
print(os.path.exists('/tmp/left'))
";
/// Leaves a file, works for some seconds and tells when and what it saw.
const SLOW_SCRIPT: &str = "\
import json, os, time
begin = time.time()
open('/tmp/NAME', 'w').close()
time.sleep(3)
files = sorted(name for name in os.listdir('/tmp') if name in ('first', 'second'))
print(json.dumps({'name': 'NAME', 'begin': begin, 'end': time.time(), 'files': files}))
";
const NAMES: [&str; 2] = ["first", "second"];

#[given("a script that opens a connection to an internet address")]
async fn connecting_script(world: &mut E2eWorld) -> anyhow::Result<()> {
    CONNECT.clone_into(&mut world.script);
    world.connect("").await
}

#[given("the GitHub source uses a known test key")]
async fn source_with_key(world: &mut E2eWorld) -> anyhow::Result<()> {
    let key = mac::new_key()?;
    world.connect(&key).await?;
    let answer = world
        .agent()?
        .run(&SOURCE_HAS_KEY.replace("KEY", &key))
        .await?;
    ensure!(answer.texts == ["True\n"], "{answer:?}");
    let backwards: String = key.chars().rev().collect();
    world.script = SEARCH_KEY.replace("YEK", &backwards);
    Ok(())
}

#[given("a script has written a file in its sandbox")]
async fn file_is_written(world: &mut E2eWorld) -> anyhow::Result<()> {
    world.connect("").await?;
    let answer = world.agent()?.run(WRITE_FILE).await?;
    ensure!(answer.texts == ["True\n"], "{answer:?}");
    Ok(())
}

#[given("two scripts that each take some seconds")]
async fn two_scripts(world: &mut E2eWorld) -> anyhow::Result<()> {
    world.connect("").await
}

#[when(
    "the agent runs a script that searches its environment, its files and its processes for this key"
)]
async fn search_key(world: &mut E2eWorld) -> anyhow::Result<()> {
    let script = world.script.clone();
    let answer = world.agent()?.run(&script).await?;
    world.answers.push(answer);
    Ok(())
}

#[when("the agent runs a second script that looks for this file")]
async fn look_for_file(world: &mut E2eWorld) -> anyhow::Result<()> {
    let answer = world.agent()?.run(LOOK_FOR_FILE).await?;
    world.answers.push(answer);
    Ok(())
}

#[when("the agent runs both at once")]
async fn run_both(world: &mut E2eWorld) -> anyhow::Result<()> {
    let mut answers = Vec::new();
    let agent = world.agent()?;
    let first = agent.begin(&SLOW_SCRIPT.replace("NAME", NAMES[0])).await?;
    let second = agent.begin(&SLOW_SCRIPT.replace("NAME", NAMES[1])).await?;
    answers.push(agent.answer(first).await?);
    answers.push(agent.answer(second).await?);
    world.answers = answers;
    Ok(())
}

#[then("the connection fails inside the script")]
fn connection_fails(world: &mut E2eWorld) -> anyhow::Result<()> {
    let text = world.failure()?.concat();
    ensure!(text.contains("File \"script.py\", line 2"), "{text}");
    ensure!(text.contains("OSError"), "{text}");
    ensure!(!text.contains("connected"), "{text}");
    Ok(())
}

#[then("the script finds nothing")]
fn finds_nothing(world: &mut E2eWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    // WHY: the two planted places prove that the search works; no other place may hold the key.
    ensure!(
        texts == ["['/proc/child/environ', '/tmp/planted'] True\n"],
        "{texts:?}"
    );
    Ok(())
}

#[then("the file is not there")]
fn file_is_gone(world: &mut E2eWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    ensure!(texts == ["False\n"], "{texts:?}");
    Ok(())
}

#[then("both end with their own result")]
fn own_results(world: &mut E2eWorld) -> anyhow::Result<()> {
    let [first, second] = results(world)?;
    ensure!(first["name"] == NAMES[0], "{first}");
    ensure!(second["name"] == NAMES[1], "{second}");
    ensure!(
        is_before(&first["begin"], &second["end"])? && is_before(&second["begin"], &first["end"])?,
        "they ran one after the other: {first} {second}"
    );
    Ok(())
}

#[then("neither sees the other's files")]
fn own_files(world: &mut E2eWorld) -> anyhow::Result<()> {
    for result in results(world)? {
        let files = result["files"].as_array().context("no files")?;
        ensure!(files == &[result["name"].clone()], "{result}");
    }
    Ok(())
}

fn is_before(earlier: &Value, later: &Value) -> anyhow::Result<bool> {
    Ok(earlier.as_f64().context("no time")? < later.as_f64().context("no time")?)
}

fn results(world: &E2eWorld) -> anyhow::Result<[Value; 2]> {
    let mut results = Vec::new();
    for answer in &world.answers {
        ensure!(!answer.is_failure, "{answer:?}");
        results.push(serde_json::from_str(&answer.texts.concat())?);
    }
    results.try_into().ok().context("there are not two results")
}
