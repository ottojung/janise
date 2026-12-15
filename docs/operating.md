# Operating Janise

This guide covers installing Janise, configuring it, writing valuations,
registering paths and running the daemon. The [design](design.md) is the
reference for the exact behavior. [Janise for AI agents](agents.md) explains
to agents working on a managed machine how to describe their data so
that Janise reclaims space where it costs least.

Janise deletes data. Until a path is registered with a valuation, its
permanent loss counts as `UNKNOWN`, which goes before anything valued
`MINOR` or worse. Register what you need to keep,
including Janise's own files and hooks, or keep them outside the managed
filesystem.

## Install

Build with Rust 1.93.0 and install the binary somewhere on your `PATH`:

```sh
make build
install -m 755 target/release/janise ~/.local/bin/janise
```

## Configure

Write `$XDG_CONFIG_HOME/janise/config.json` (by default
`~/.config/janise/config.json`). Every key is required. Set a script you
do not use to `null`:

```json
{
  "wake_up_interval": "5 minutes",
  "space_limit_light": "70GB",
  "space_limit_emergency": "10GB",
  "root": "/",
  "valuation_instruction_limit": 1000000000,
  "valuation_memory_limit": "32MB",
  "output_limit": "8MB",
  "invocation_timeout": "1 minute",
  "deleted_path_retention": "10 days",
  "agent_script": "/home/me/.local/share/janise-hooks/agent.sh",
  "notification_script": null
}
```

`valuation_instruction_limit` bounds each valuation's metered
WebAssembly work (wasmi fuel, roughly one unit per executed instruction).
`valuation_memory_limit` bounds each valuation's whole process, and
`output_limit` bounds the output Janise accepts from a valuation or the
agent. `invocation_timeout` limits every hook, the agent and each
valuation in wall-clock time. `deleted_path_retention` is how long
Janise keeps the registration of a path it deleted once nothing happens
at the path (see Retention).

Sizes take the decimal units `B`, `KB`, `MB`, `GB` and `TB`; intervals
take a positive whole number of `seconds`, `minutes` or `days` (or
`second`, `minute`, `day`). The limits
must satisfy emergency < light. Each reachable filesystem has its own
pressure budget. The configured `root` is
the namespace Janise manages, including mounts beneath it. Mounts
sharing storage share a pressure budget. Overlapping aliases are not
counted twice; use consistent registrations for aliased data, otherwise
Janise leaves the ambiguous region alone. Bins are automatically placed
within each required mount, with a sibling fallback if necessary; they
are not configurable. Janise never selects a mount point or recursively
deletes across one. Register a mount as INFINITE to protect its governed
contents; nested registrations can override it.
Paths must be absolute. The configuration is reloaded at every wake-up.

Then create the registry, a SQLite database at
`$XDG_DATA_HOME/janise/registry.sqlite` (by default
`~/.local/share/janise/registry.sqlite`):

```sh
janise init
```

## Write a valuation

A valuation is a WebAssembly module for WASI preview 1. Janise runs it
with the registered path as its only argument, the root preopened
read-only at its own absolute path, an empty environment and closed
stdin. It can read anything beneath the root, but no path, including a
symlink, can lead it outside the root; absolute symlinks are not
followed. Janise needs Linux 5.8 or later for mount-aware deletion and read-only valuations. It must print one
JSON object on stdout:

```json
{"recovery_seconds": 1200, "permanent_loss": "NONE", "text": "Rebuildable with cargo build. target/ holds build outputs."}
```

Put any descriptive information about the path in the valuation’s `text`
field. Explain what takes up space, why it is kept, what recovery would
involve, and what is uncertain. Janise’s agent reads this text, and Janise
copies it from successful finite valuations into staging and deletion notices.

`permanent_loss` is one of `NONE`, `UNKNOWN`, `MINOR`, `MAJOR` and
`CRITICAL`, in the order Janise deletes them; `recovery_seconds` is a nonnegative number or `null` when no
estimate is possible. `{"permanent_loss": "INFINITE"}` protects
everything the registration governs unless a nested registration says
otherwise. A valuation that fails in any way, including by exceeding
the instruction, memory, output or time limit, loses its stored module. Janise
logs the failure and treats the path as `UNKNOWN` until it is registered again,
whatever its ancestors' valuations.

The second argument is a JSON snapshot with `available_bytes` and
`target_free_bytes` for estimating how much space to propose reclaiming.

To propose just one descendant, output a relative `subpath` along with
the recovery time and loss rating for that descendant. For example,
`{"subpath":"cache/obsolete","recovery_seconds":20,"permanent_loss":"NONE"}`
proposes only `cache/obsolete`. Omit `subpath` or use `"."` to propose the
whole item. An invalid proposal rates the normal parent region as
`UNKNOWN`; normal mount, registration, bin, and symlink boundaries still
apply. Janise asks the valuation again after a live deletion if more
space is needed.

A Rust valuation can use the standard library to inspect the filesystem:

```rust
fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let has_git = std::path::Path::new(&path).join(".git").is_dir();
    let loss = if has_git { "MINOR" } else { "MAJOR" };
    println!(r#"{{"recovery_seconds": 3600, "permanent_loss": "{loss}"}}"#);
}
```

```sh
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
```

## Register paths

```sh
janise register --path /workspace/project --valuation project.wasm \
    --notification-script notify.sh
janise list
janise unregister --path /workspace/project
```

Registration copies the module and scripts into a private store; Janise
never runs or deletes your originals. It then runs the valuation once
on the path under your configuration's limits, so write the
configuration first. If the valuation fails, `janise register` fails
and records nothing. To change them, register the path
again. Registrations may be nested and may name paths that do not exist
yet. `janise list` shows each registration, and for a path Janise
deleted, when the path became idle.

Janise keeps paths exact even when they are not valid UTF-8; the
registry stores their bytes. In `janise list`, the agent's JSON and log
messages, `%` is written
`%25` and each byte that is not valid UTF-8 is written `%XX` in uppercase
hexadecimal, so `caf\xE9` appears as `caf%E9`. `janise register` and
`janise unregister` take the real path, not the encoded form.

## Retention

When Janise moves a registered path out of its live location, it keeps
the registration and its
stored copies, and starts a retention clock. The path is idle while it
is missing or is a directory holding only `JANISE_NOTISE.md`. Anything
else there, such as new files or the notice being deleted, restarts the
clock, and so do the path becoming idle again and a change between
those two idle forms. Once the path
has been idle for `deleted_path_retention`, Janise
removes the registration and its store and logs it. Registering the path
again stops the clock. Janise checks these paths at every wake-up.

## Hooks

Hooks are executables run directly with the root as working directory,
the daemon's environment and the `invocation_timeout` limit, after which
their whole process group is killed.

- A notification script receives the original path and why it was moved
  or deleted. Without one, a moved directory gets `JANISE_NOTISE.md` at
  its old location with its exact bin path and restore instructions.
- The global notification script receives `--urgency LOW` or
  `--urgency HIGH`, the original path and the reason.
- The agent reads JSON describing pressure and eligible candidates on
  stdin. It prints `{"delete": ["/path", "/other"]}` with one to sixteen eligible paths, optionally
  with a short `reason`.
  Paths in both directions use the `%XX` encoding above. A missing or
  invalid choice, a timeout or any failure uses Janise's own ranking.
  By default Janise consults the agent only under light pressure.
  Emergency bin purges never consult it. Both live and dry runs log the
  recommendation and its reason when available.

### Example: Antonina adviser

[`examples/antonina-agent.sh`](../examples/antonina-agent.sh) asks a fresh
Antonina agent to recommend one eligible item and checks its recommendation
against the shortlist. The agent does not perform cleanup. The prompt
prefers a low-loss item for reversible staging even if it will not close
the whole gap. Timeouts and unusable replies report a failure, so Janise
uses its own ranking instead.

For a normal deployment, set `JANISE_ANTONINA_IMAGE` to a trusted,
locally available Podman image containing `antonina`, its model backend,
`jq` and GNU `timeout`. `JANISE_ANTONINA_NETWORK` controls the container
network and defaults to `none`. The launcher does not pull images or
mount the host workspace or host service sockets. Its root is read-only,
with writable temporary state for the local Antonina and OpenCode services.

#### Use the free OpenCode Go models

Point `agent_script` at [`antonina-go-agent.sh`](../examples/antonina-go-agent.sh),
alongside the generic launcher and [free model list](../examples/antonina-go-models.json).
The example uses only the listed Go models and lets Antonina skip unavailable
ones. It does not use the operator’s normal Antonina model list or fall back
to paid models. Free availability is set by OpenCode and can change.

Supply the Go bootstrap as `antonina` on the image’s PATH; put the packaged
Antonina release under `/opt/antonina` and provide Node.js and OpenCode in
the image. Set `JANISE_ANTONINA_IMAGE` and a container network that can reach
OpenCode Go, such as `JANISE_ANTONINA_NETWORK=pasta` for rootless Podman.
On the host, the launcher reads only the existing Go login from Antonina’s
managed OpenCode profile. Override that profile directory with
`JANISE_ANTONINA_OPENCODE_STATE` if needed. Its single credential bundle
is placed in a private runtime directory for this invocation, mounted
read-only, and removed when the launcher exits. The bootstrap imports it
into the container’s temporary OpenCode profile; it never connects to
the host OpenCode service from the container or writes its database.

The provider sees numeric pressure and candidate aliases with ratings,
recovery estimates and coarse descriptions. Actual paths, arbitrary
valuation text and host files are not sent. Optional
`JANISE_ANTONINA_PROTECTED_PATH` excludes one path and its descendants
from the advisor’s shortlist. To verify the integration without deleting
data, run `janise run --dry --one --with-agent` and check the recommendation
and reason in the log.

## Inspect a valuation

```sh
janise valuate /workspace/project
janise valuate /workspace/project --module ./valuation.wasm --instructions 1000000
janise valuate --path /workspace/project --memory 64MB
```

Without a module override, Janise runs the nearest registration's module on
its registered path. An override runs on the requested path instead.
Limits default to configuration values; memory accepts bytes or decimal
units (e.g. `64MB`). The JSON identifies the source and result. Unregistered
paths report UNKNOWN; failures report UNKNOWN, the failure reason, and exit
unsuccessfully. No registration, module or collection state is changed.
A proposed subpath is not permission to delete anything. For an explicit
module, `--raw` prints the module's stdout unchanged. Janise itself invokes
that same command for valuation subprocesses. See `janise valuate --help`
for root, output, pressure-target and timeout overrides.

## Locate moved or deleted data

`janise whereis /absolute/or/relative/path` reports live data, recoverable bin
locations and the time of each known permanent purge. It also looks up an
ancestor that was moved as a directory. History of completed or missing
payloads is retained for seven days; still-held payloads do not expire.
A missing payload without a confirmed purge may have been restored manually.
The command is read-only.

## Run Janise

Every successful live deletion logs measured free bytes after removal.
A reversible move logs real free space and the effective total including
its bin credit. Moving something into the bin does not free disk space.
Known failed purges contribute no bin credit; logs distinguish blocked
bytes. The automatic live daemon checks real pressure every five seconds
between normal wake-ups and wakes early on a newly crossed emergency limit.

`janise run` performs one live wake-up and exits. Add `--daemon` to
repeat at the configured interval. Only one live run may use a registry at
a time. The daemon logs to stdout and stderr, so let the service supervisor
keep the logs. Candidate discovery, valuation, directory sizing and agent
consultation log their start and elapsed time so you can see which operation
is still running. A systemd user unit, for example
`~/.config/systemd/user/janise.service`:

```ini
[Unit]
Description=Janise filesystem janitor

[Service]
ExecStart=%h/.local/bin/janise run --daemon
Restart=on-failure

[Install]
WantedBy=default.target
```

```sh
systemctl --user daemon-reload
systemctl --user enable --now janise
journalctl --user -u janise -f
```

To see what one wake-up would do without changing anything, run

```sh
janise run --dry
```

It wakes up once with the current configuration and registry. Use
`janise run --daemon --dry` for repeating previews. Each preview prints
the available space for each filesystem and predicts reversible moves or
permanent purges as `janise: would ...` lines. Moves only
increase simulated effective free space. Permanent deletions increase
simulated real free space. It changes no files or bin records and can run
while the daemon runs.

Options combine independently:

- `--mode auto` (the default) uses real free bytes for emergency purges
  and effective free bytes (real plus reclaimable bin bytes) for reversible
  staging. `--mode light` only stages, even at emergency. `--mode critical` uses the same
  free-space thresholds for staging and purging but does not consult the
  agent by default. Interactive critical is an explicit exception that
  can approve permanent deletions regardless of free space.
- `--with-agent` and `--without-agent` override consultation defaults in
  live and dry runs. They are mutually exclusive. Invalid responses
  always fall back to Janise's own ranking. Purging already binned items
  uses their retained valuations, never the agent.
- `--one` processes the first selected target and stops for this
  wake-up. A directory or `.` batch is one selection. It also skips
  forgetting missing bin records and registry-retention cleanup. Combine it with
  `--dry` to preview only that selection; with `--daemon` the limit applies
  separately to each wake-up.
- `janise run --dry --mode critical --with-agent --one` consults the agent
  for one preview without Janise deleting anything. Only use this with
  an agent hook you trust to make recommendations without making
  changes of its own.

The daemon can delete only what its user may rename. Running it for a
whole system root requires a user with that access.

## Approve deletions interactively

Run a supervised cleanup with:
```sh
janise run --interactive
```

Janise asks before each selected move or permanent deletion. Add `--mode critical` to keep
asking even after the configured space limits are satisfied. That mode
continues until you stop or nothing eligible remains; skip, infinite
ratings, and ordinary boundary checks still apply. Choose:

1. **Yes:** perform the displayed move or deletion.
2. **Skip:** ignore the entire governing registration for this run, including
   other subpaths it might propose. Independently registered descendants keep
   their own eligibility. For an unregistered item, skip only that path.
3. **Whole parent:** apply the action to the registered path instead of the proposed
   subpath, without unregistering it. This is available only when ordinary
   registration, mount, alias and bin boundaries allow it. The subpath's
   loss rating and recovery estimate do not apply to the whole parent.
4. **Stop:** end the run without deleting the current item. End of input
   also stops the run.

Adding `--one` limits the run to one approved selection; skipping an item
does not count. With `--dry`, the choices only change the preview.
Interactive mode is for a single supervised run, not `--daemon`. It leaves
expired registrations and failed valuation modules alone. Already binned
items are purged only with individual approval in this mode.
