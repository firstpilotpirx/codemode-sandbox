# sandbox-probes

Throwaway probes of microsandbox 0.8.5 on a Mac with Apple Silicon. They are not product code. What they found and what
was decided: [ADR-003](../../docs/decisions/ADR-003-sandbox-runtime.md). The complete run behind it:
[results/2026-12-17.txt](results/2026-12-17.txt). A second run with stricter checks and every control:
[results/2026-12-17-second-run.txt](results/2026-12-17-second-run.txt).

## Run

Needs `cargo-deny` 0.20.2 for `dependencies`. The first commands download the runtime (checked by SHA-256) and the
Python image.

```sh
cd spikes/sandbox-probes
cargo run --release --locked -- setup          # always first
cargo run --release --locked -- hello          # Python in a VM, both ways
cargo run --release --locked -- network        # one probe; `--help` lists the others
cargo run --release --locked -- --way library network
cargo run --release --locked -- --control network   # the control: must print FAIL
cargo run --release --locked -- all --output /tmp/probes.txt
cargo run --release --locked -- sleep-watch    # start the sleep watcher, or show what it saw
```

- Each line reads `probe | way | target | result | detail`. The exit code is 1 when a line says FAIL.
- `network` (program way), `cleanup`, `dependencies` and therefore `all` print FAIL: these are the findings of ADR-003.
- `all` empties `~/.codemode-sandbox-probe/m` and `s` first. It took 25 minutes on a busy Mac; run it under the machine
  lock, because other work changes the times.
- `folder` and `cover` run the library way only. `cargo build --no-default-features` builds without the library.

## What stays on the disk

Everything is under `~/.codemode-sandbox-probe`; `~/.microsandbox` is never touched.

| Path | Holds |
| --- | --- |
| `m/`, `s/` | the runtime and image of the probes (about 260 MB), their sockets |
| `sw/`, `ss/`, `sleep-watch*` | the same for the sleep watcher, its program, PID and result |
| `target/` in this folder | build output |

The watcher runs in the background with two VMs until 7 days or 5 sleeps have passed. It never puts the Mac to sleep.

## Remove

```sh
cargo run --release --locked -- sleep-watch --stop
rm -r ~/.codemode-sandbox-probe
cargo clean
```
