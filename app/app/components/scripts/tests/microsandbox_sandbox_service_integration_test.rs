//! The sandboxes, as real VMs.

mod vm;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use microsandbox::{Context as _, LocalContext, NetworkPolicy, Sandboxes};
use scripts::{
    ErrorTailValueObject, MicrosandboxSandboxService, SandboxError, SandboxService,
    ScriptEndingEnum, ScriptValueObject,
};
use tokio::net::TcpListener;
use tokio::time::Instant;
use vm::{PreparedMac, Silent, script, spec};

const ENDLESS: &str = "print('begun', flush=True)\nwhile True: pass";
const SHORT: Duration = Duration::from_secs(2);
const SOON: Duration = Duration::from_secs(5);
const BEGIN: Duration = Duration::from_secs(1);
/// Leaves a file, waits for the other script's and tells what it sees.
const SHARED_FOLDER: &str = "\
import os, time
open('/tmp/NAME', 'w').close()
time.sleep(2)
print(sorted(name for name in os.listdir('/tmp') if name in 'ab'))
";
/// Ends well only when an address on the internet answers.
const NETWORK_SCRIPT: &str = "\
import socket
socket.create_connection((\"1.1.1.1\", 443), timeout=10).close()
print(\"connected\")
";

/// The library as a test uses it, beside the adapter.
fn library(mac: &PreparedMac) -> Result<Sandboxes> {
    let home = mac.folder.runtime();
    let context = LocalContext::builder()
        .config_path(home.join("config.json"))
        .home(home)
        .build()?;
    Ok(context.sandboxes())
}

#[tokio::test]
async fn a_script_prints_and_ends_with_its_code() {
    let mac = PreparedMac::take().await.unwrap();

    let result = mac
        .run("import sys\nprint('out')\nprint('err', file=sys.stderr)\nsys.exit(3)")
        .await
        .unwrap();

    assert_eq!(result.ending, ScriptEndingEnum::Ended { exit_code: 3 });
    assert_eq!(result.printed.text(), "out\n");
    assert_eq!(result.error_tail.text(), "err\n");
}

#[tokio::test]
async fn output_past_the_limit_is_counted_and_not_kept() {
    let mac = PreparedMac::take().await.unwrap();

    let result = mac.run("print('x' * 5242879)").await.unwrap();

    assert!(result.is_success());
    assert_eq!(result.printed.total_bytes(), 5_242_880);
    assert_eq!(result.printed.text().len(), 65536);
}

#[tokio::test]
async fn a_script_is_stopped_at_its_time_limit_and_its_sandbox_goes() {
    let mac = PreparedMac::take().await.unwrap();
    let sandbox = mac.create().await.unwrap();
    let endless = ScriptValueObject {
        time_limit: SHORT,
        ..script(ENDLESS)
    };
    let start = Instant::now();

    let result = mac.sandboxes.run(&sandbox, &endless).await.unwrap();
    mac.sandboxes.destroy(&sandbox).await;

    let ending = ScriptEndingEnum::TimeLimitReached { limit: SHORT };
    assert_eq!(result.ending, ending);
    assert_eq!(result.printed.text(), "begun\n");
    assert!(start.elapsed() < SOON, "{:?}", start.elapsed());
    assert!(library(&mac).unwrap().get(&sandbox.name()).await.is_err());
}

#[tokio::test]
async fn a_sandbox_that_dies_is_lost_and_the_next_script_runs() {
    let mac = PreparedMac::take().await.unwrap();
    let sandbox = mac.create().await.unwrap();
    let vm = library(&mac).unwrap().get(&sandbox.name()).await.unwrap();
    let endless = script(ENDLESS);
    let killed = async {
        tokio::time::sleep(BEGIN).await;
        vm.kill().await
    };

    let (result, kill) = tokio::join!(mac.sandboxes.run(&sandbox, &endless), killed);
    mac.sandboxes.destroy(&sandbox).await;

    kill.unwrap();
    assert_eq!(result.unwrap().ending, ScriptEndingEnum::SandboxLost);
    assert!(mac.run("print(1)").await.unwrap().is_success());
}

#[tokio::test]
async fn two_scripts_at_once_do_not_see_each_other() {
    let mac = PreparedMac::take().await.unwrap();
    let code = |name: &str| SHARED_FOLDER.replace("NAME", name);
    let (code_a, code_b) = (code("a"), code("b"));

    let (first, second) = tokio::join!(mac.run(&code_a), mac.run(&code_b));

    assert_eq!(first.unwrap().printed.text(), "['a']\n");
    assert_eq!(second.unwrap().printed.text(), "['b']\n");
}

#[tokio::test]
async fn a_script_has_no_rights_and_no_variable_of_the_mac() {
    let mac = PreparedMac::take().await.unwrap();

    let result = mac
        .run("import os\nprint(os.getuid(), os.getcwd(), os.environ.get('CARGO_PKG_NAME'))")
        .await
        .unwrap();

    assert_eq!(result.printed.text(), "1000 /tmp None\n");
}

#[tokio::test]
async fn a_script_reaches_no_network() {
    let mac = PreparedMac::take().await.unwrap();

    let result = mac.run(NETWORK_SCRIPT).await.unwrap();

    assert_eq!(result.ending, ScriptEndingEnum::Ended { exit_code: 1 });
    assert!(tail(&result.error_tail).contains("OSError"));
}

/// The control of the test above: the same script succeeds where the network is on.
#[tokio::test]
async fn the_same_script_succeeds_with_a_network() {
    let mac = PreparedMac::take().await.unwrap();
    let vm = library(&mac)
        .unwrap()
        .builder("cms-control")
        .image(mac.pins.image.as_str())
        .ephemeral(true)
        .max_duration(Duration::from_mins(1))
        .network(|network| network.policy(NetworkPolicy::allow_all()))
        .create()
        .await
        .unwrap();

    let output = vm.exec("python", ["-c", NETWORK_SCRIPT]).await;
    vm.destroy().await.unwrap();

    assert_eq!(output.unwrap().stdout().unwrap(), "connected\n");
}

/// A service whose image only a registry on this Mac could give, and that registry's door.
async fn with_missing_image(
    mac: &PreparedMac,
) -> Result<(MicrosandboxSandboxService, TcpListener)> {
    let registry = TcpListener::bind("127.0.0.1:0").await?;
    let digest = "0".repeat(64);
    let image = format!("{}/python@sha256:{digest}", registry.local_addr()?);
    let service = MicrosandboxSandboxService::new(mac.folder.clone(), image)?;
    Ok((service, registry))
}

async fn is_asked(registry: &TcpListener) -> bool {
    tokio::time::timeout(BEGIN, registry.accept()).await.is_ok()
}

#[tokio::test]
async fn a_missing_image_is_an_error_and_is_not_fetched() {
    let mac = PreparedMac::take().await.unwrap();
    let (service, registry) = with_missing_image(&mac).await.unwrap();

    let outcome = service.create(spec()).await;

    assert!(matches!(outcome, Err(SandboxError::Unusable(_))));
    assert!(!is_asked(&registry).await);
}

/// The control of the test above: the preparation does ask the registry.
#[tokio::test]
async fn the_preparation_fetches_a_missing_image() {
    let mac = PreparedMac::take().await.unwrap();
    let (service, registry) = with_missing_image(&mac).await.unwrap();
    let fetching = tokio::spawn(async move { service.create_with_fetch(spec(), &Silent).await });

    let asked = is_asked(&registry).await;
    drop(registry);

    assert!(asked);
    assert!(fetching.await.unwrap().is_err());
}

#[tokio::test]
async fn a_closed_service_ends_its_scripts_and_starts_no_new_one() {
    let mac = PreparedMac::take().await.unwrap();
    let sandbox = mac.create().await.unwrap();
    let endless = script(ENDLESS);
    let closed = async {
        tokio::time::sleep(BEGIN).await;
        mac.sandboxes.close().await;
    };

    let (result, ()) = tokio::join!(mac.sandboxes.run(&sandbox, &endless), closed);
    mac.sandboxes.destroy(&sandbox).await;

    assert_eq!(result.unwrap().ending, ScriptEndingEnum::SandboxLost);
    let refused = Arc::clone(&mac.sandboxes).create(spec()).await;
    assert_eq!(refused, Err(SandboxError::Closed));
    assert!(library(&mac).unwrap().get(&sandbox.name()).await.is_err());
}

fn tail(error_tail: &ErrorTailValueObject) -> String {
    error_tail.text()
}
