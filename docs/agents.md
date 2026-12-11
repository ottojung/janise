# Janise for AI agents

This guide is for an AI agent that works on a machine where Janise runs:
a coding agent, an assistant with a shell, or the program the operator
configured as Janise's own agent. It explains why files can disappear,
how to read what Janise writes, and how to keep important work safe.
The [design](design.md) is the exact reference and the
[operating guide](operating.md) covers installation and configuration.

## The one thing to know

Janise is a filesystem janitor. When free space on its filesystem runs
low, it deletes things, one at a time, until enough space is free again.
It deletes whatever is cheapest to lose first, and it learns what is
cheap only from **registrations**: paths that someone registered with a
small program, a **valuation**, that says what losing them would cost.

Anything nobody registered counts as `UNKNOWN` loss. That is deleted
after anything valued `NONE`, but **before** anything valued `MINOR`,
`MAJOR` or `CRITICAL`. So your unregistered work is among the first
things to go once the disk fills up. Deleted data is gone: Janise
empties its bin right away (see [Recovery](#recovery)).

If you only do one thing, do this: keep work you care about committed
and pushed, or outside the filesystem Janise manages, or under a
registration that values it highly.

## First steps on a new machine

1. Check whether Janise is installed and running:

   ```sh
   command -v janise
   systemctl --user status janise    # if the operator uses the systemd unit
   ```

2. Read its configuration, a JSON file, by default
   `~/.config/janise/config.json` (or `$XDG_CONFIG_HOME/janise/config.json`).
   Note `root` (everything
   on that filesystem beneath it is managed), `bin`, the three space
   limits and `wake_up_interval`.

3. Compare free space with the limits. Janise measures the space
   available to unprivileged users on the filesystem holding `root`,
   which is what `df` shows as available:

   ```sh
   df -B1 --output=avail /    # use the configured root
   ```

4. See what is registered, if you run as the user that runs Janise
   (with the same `XDG_CONFIG_HOME` and `XDG_DATA_HOME`):

   ```sh
   janise list
   ```

   Each registered path governs everything beneath it, unless a more
   specific registration lies inside it. A line
   `deleted, idle since: ...` marks a registration whose path Janise
   deleted (see Deletion notices).

5. Look for messages Janise already left in your working directories:

   ```sh
   find /path/to/your/work -name 'JANISE_WARNING-*.md' -o -name 'JANISE_NOTISE.md'
   ```

## When Janise acts

Janise wakes up every `wake_up_interval` and measures free space once.
What it does depends on where free space falls:

| Free space | What Janise does |
| --- | --- |
| At or above `space_limit_warning` | Nothing. It does not even look at the files. |
| Below the warning limit, at or above `space_limit_light` | Deletes nothing. It works out what it would delete first and, if that is a directory, warns it. |
| Below the light limit, above `space_limit_emergency` | Light pressure. Deletes one item at a time, warning each directory just before deleting it, until free space reaches the light limit again. Its own agent, if configured, may choose the item or wait. |
| At or below the emergency limit | Emergency. Deletes in its fixed order with no warnings and without asking its agent, until free space rises again. |

To see what Janise would do at a wake-up now, run `janise run --dry`
as Janise's user. It changes nothing and prints each deletion and
warning it would make, with the reason. It never runs the configured
agent: under light pressure it reports that it would consult one and
predicts deterministic choices instead.

A warning is advice, not a grace period. Under light pressure the
directory is warned and then deleted in the same wake-up. The useful
warning is the earlier forecast, written while free space is still
between the warning and light limits. When you see one, act then.

## What Janise can delete, and in what order

Janise never deletes the configured root itself, never looks into its
bin, and skips anything on another filesystem. Everything else beneath
the root is made of **candidates**: whole subtrees that contain no more
specific registration. A directory with a registration somewhere inside
it is not deleted as a whole; Janise looks at its children instead, so
it can delete `/workspace/notes.md` without touching a registered
`/workspace/project`. Files and symlinks are deleted as entries.

Each candidate takes the valuation of its nearest registered ancestor,
including itself. Without a registration, or when that registration's
valuation has failed, it is `UNKNOWN` with an unknown recovery time.
A failed valuation never borrows an ancestor's value, so in Janise's
own order a failing registration inside an `INFINITE` one is
unprotected and can be deleted.

Janise excludes `INFINITE` candidates and deletes the rest in this order:

1. lower permanent loss first: `NONE`, `UNKNOWN`, `MINOR`, `MAJOR`,
   `CRITICAL`;
2. then shorter recovery time first, with unknown recovery last;
3. then the item accessed longest ago;
4. then the larger item;
5. then by path.

`NONE` loss with zero recovery seconds is the cheapest possible.
Janise deletes the first such item it finds in path order without
valuing the rest. Under light pressure, Janise's own agent may pick
any finite candidate instead of the first one, or decide to wait.

Janise runs valuations again before every decision, so a valuation sees
what the previous deletions left. Values can change as a tree is
emptied (see [Write valuations that stay true](#write-valuations-that-stay-true)).

## What the permanent loss levels mean

| Level | Meaning | Typical example |
| --- | --- | --- |
| `NONE` | Nothing useful is lost for good; at most time to rebuild. | Build outputs, caches, downloaded packages |
| `UNKNOWN` | The consequences cannot be assessed. Every unregistered item is `UNKNOWN`. | Anything nobody registered |
| `MINOR` | Limited lasting harm. | A clone whose only unique content is a little unpushed work |
| `MAJOR` | Significant work or functionality is lost. | Experiment results that took days to compute |
| `CRITICAL` | Severe lasting consequences. | The only copy of important data |
| `INFINITE` | Never delete. | Signed contracts, the system, Janise's own files |

`recovery_seconds` is the time it would take to restore the useful state
if that were needed: fetching, rebuilding and manual work. `0` means
nothing needs restoring; `null` means no estimate is possible, which
is not the same as zero.

`UNKNOWN` is an honest answer for "I cannot tell", and Janise treats it
as only slightly worse than `NONE`. If losing something would actually
hurt, say so with `MINOR` or higher.

## Reading what Janise tells you

The operator can replace any of these with custom scripts, so a
registration may deliver its messages somewhere else, such as chat or
email. These are the defaults.

### Warning files

A warning is a Markdown file in the directory concerned, named
`JANISE_WARNING-<16 hex digits>.md`:

```markdown
# Janise warning

Date: 2026-12-11T05:17:58Z

Janise may delete /workspace/project/target soon if free space on / stays low: it is below 50000000000 bytes, and Janise deletes below 20000000000 bytes. The valuation registered for /workspace/project/target expects NONE permanent loss and recovery in 1200 seconds. Rust build outputs. cargo build recreates them in about 20 minutes.
```

The date is UTC. Each distinct message gets its own file, so warnings
accumulate; a repeated message does not create a new file and keeps its
first date. Janise does not tidy warning files away, so remove them
yourself once you have dealt with them. They are ordinary files, so
collection can delete one, or the directory that holds it, like any
other content. A warning about a file is
written into the file's directory. Warnings come in three kinds:

- **Forecast**: "Janise may delete X soon". X is the next thing Janise
  would delete. Free space is low but nothing has been deleted yet.
- **Failed valuation**: "The valuation registered for X failed: ...".
  The registration's program crashed, printed invalid output or ran
  past a limit. Janise deleted the stored program, so everything the
  registration governs counts as `UNKNOWN`, even under an
  `INFINITE` ancestor. Fix the program and register the path again
  soon.
- **Space question**: "Janise's agent asks about the space used by X:
  ...". Janise's own agent thinks X is too valuable to delete but too
  large. See [Answering a space question](#answering-a-space-question).

### Deletion notices

When Janise deletes a directory, it recreates the directory holding only
`JANISE_NOTISE.md` (the spelling is intentional):

```markdown
# Deleted by Janise

Janise deleted /workspace/scratch because only 9000000000 bytes were available on /, below the light limit of 20000000000 bytes. No registration applies to it, so its permanent loss is UNKNOWN and its recovery time unknown.
```

The notice says why and with which valuation. A directory holding only
its notice counts as already cleared. Once you put data back, it is an
ordinary candidate again; remove the notice when you are done with it.
A deleted file gets no notice; its directory's registration may still
have a custom notification script, and the operator may have a global
one.

When the deleted path was registered, Janise keeps the registration for
`deleted_path_retention` (for example 10 days) after the path goes
idle, then removes it. The path is idle while it is missing or holds
only its notice. Putting anything at the path, deleting the notice, or
removing the notice's directory restarts that period, and registering
the path again keeps the registration for good. So if you rebuild a
deleted registered directory, its registration keeps applying; if you
abandon it, the registration disappears on its own.

### The daemon's log

The daemon logs each warning and deletion, so with the systemd unit
you can read the full history:

```sh
journalctl --user -u janise --since today
```

## Protecting important work

From most to least robust:

1. **Keep a copy elsewhere.** Commit and push, or copy results to
   storage outside the managed filesystem. This is the only protection
   that survives every mistake, including a wrong valuation.
2. **Keep it off the managed filesystem.** Janise only deletes beneath
   `root` on that one filesystem.
3. **Register it with an honest valuation.** `INFINITE` excludes the
   whole subtree; `CRITICAL` and `MAJOR` put it at the end of the queue.
4. **Shrink it.** Delete your own caches and build outputs, or register
   them separately as `NONE` so that Janise takes them first and leaves
   the rest alone.

Some cautions:

- `INFINITE` protects everything beneath the path except nested
  registrations. Anyone who registers a path inside yours with a lower
  value makes that part deletable.
- Protection depends on the valuation working. A valuation that fails
  is deleted, and the path counts as `UNKNOWN` until it is registered
  again, even inside an `INFINITE` registration. A nested registration
  with a fragile valuation can therefore expose data its ancestor
  protects. Check for failure warnings.
- Do not mark everything `INFINITE`. If Janise can free no space, the
  disk fills up and everything on it stops working.
- Register only what is yours or what you were asked to look after.

## Registering a path

Registration needs the operator's Janise setup: you must run as the user
whose `XDG_CONFIG_HOME` and `XDG_DATA_HOME` hold Janise's configuration
and registry, and the configuration must exist.

```sh
janise register --path /workspace/project --valuation project.wasm \
    --metadata "main checkout of the billing service"
```

- `--path` and `--valuation` are required. `--warning-script`,
  `--notification-script` and `--metadata` are optional.
- Janise copies the module and scripts into its own store, so later
  changes to your files have no effect. To change anything, register the
  same path again; that replaces the old registration.
- Janise runs the valuation once on the path, under the configured
  limits. If it fails in any way, registration fails, prints the reason
  and records nothing; the old registration, if any, stays. Success
  prints nothing.
- The path need not exist yet. Your valuation runs on it all the same,
  so it must cope with a missing path.
- `janise unregister --path /workspace/project` removes a registration.
  `janise list` shows them all.
- A registration whose path Janise deletes lasts until the path has been
  idle for `deleted_path_retention`; see Deletion notices.

A warning script receives the directory and the reason as its two
arguments. A notification script receives the deleted path and the
reason. Both run with the root as working directory and must finish
within `invocation_timeout`.

## Writing a valuation

A valuation is a WebAssembly program for WASI preview 1. Janise runs it
with the registered path as its only argument. It can read, but not
change, anything beneath the configured root, which appears at its own
absolute path. Absolute symlinks are refused, and so is any path that
leaves the root. It has no environment variables, no stdin and no
network. It must print exactly one JSON object on stdout:

```json
{"recovery_seconds": 1200, "permanent_loss": "NONE", "text": "Rust build outputs; cargo build recreates them in about 20 minutes."}
```

or, to protect the path completely:

```json
{"permanent_loss": "INFINITE", "text": "Signed contracts; no other copy exists."}
```

Both `recovery_seconds` and `permanent_loss` are required for a finite
valuation. `text` is optional, but write it. Janise copies it into its
warnings and notices, and its agent reads it when deciding what to
delete. Explain the recovery route, what is uncertain, and, for a large
item, what takes up the space and why it is kept. Other fields are
ignored.

Everything below is a failure, after which Janise deletes the stored
module and warns:

- a crash or nonzero exit;
- output that is not one valid JSON object;
- more than `valuation_instruction_limit` units of work;
- more than `valuation_memory_limit` of memory;
- more than `output_limit` bytes of output;
- running longer than `invocation_timeout`, even when only the machine
  was slow.

### Example: three valuations in Rust

Make a small crate with one binary per valuation:

```toml
# Cargo.toml
[package]
name = "valuations"
version = "0.1.0"
edition = "2024"

[profile.release]
opt-level = "s"
```

`src/bin/keep.rs` protects a path completely:

```rust
fn main() {
    println!(r#"{{"permanent_loss": "INFINITE", "text": "Signed contracts; no other copy exists."}}"#);
}
```

`src/bin/cache.rs` marks build outputs as free to delete:

```rust
fn main() {
    println!(
        r#"{{"recovery_seconds": 1200, "permanent_loss": "NONE", "text": "Rust build outputs. cargo build recreates them in about 20 minutes. They take most of the checkout's space because three toolchains are cached."}}"#
    );
}
```

`src/bin/checkout.rs` inspects the path. A checkout with a remote is
cheap to restore; one without is not:

```rust
use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let path = Path::new(&path);
    if !path.exists() {
        println!(r#"{{"recovery_seconds": 0, "permanent_loss": "NONE", "text": "Nothing is there yet."}}"#);
        return;
    }
    let config = std::fs::read_to_string(path.join(".git/config")).unwrap_or_default();
    if config.contains("[remote \"") {
        println!(
            r#"{{"recovery_seconds": 1800, "permanent_loss": "MINOR", "text": "Git checkout with a remote: clone again and rebuild in about 30 minutes. Uncommitted and unpushed work would be lost. target/ is registered separately as a build cache."}}"#
        );
    } else {
        println!(
            r#"{{"recovery_seconds": null, "permanent_loss": "MAJOR", "text": "Work without a remote copy; most of it could not be restored."}}"#
        );
    }
}
```

Try the logic natively first, then build for WASI and register:

```sh
cargo run --bin checkout -- /workspace/project
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
W=target/wasm32-wasip1/release
janise register --path /workspace/project --valuation $W/checkout.wasm
janise register --path /workspace/project/target --valuation $W/cache.wasm
janise register --path /workspace/contracts --valuation $W/keep.wasm
```

With these registrations, a full disk costs `target/` first, then
unregistered items, then the checkout's other entries, and never
`contracts/`. The native run reads the real filesystem without the
sandbox, so a valuation that works natively can still fail under
Janise, for example by following an absolute symlink. Registration
catches that.

### Write valuations that stay true

Janise runs the valuation again before every decision, and the checkout
above is valued entry by entry because `target/` inside it is registered
separately. Once Janise deletes the checkout's `.git`, the same program
finds no remote and answers `MAJOR`, and Janise may go on to delete
`src/` as a `MAJOR` item. Values that depend on things Janise itself can
delete are fragile. Rules of thumb:

- Value the worst case. If unpushed work might exist, say `MAJOR`, or
  check for it and say so in `text`.
- Keep valuations fast and small: no full-tree scans, and stay well
  inside the limits on a loaded machine.
- Handle a missing path and unreadable files without crashing.
- Print exactly one JSON object and nothing else on stdout.

## Answering a space question

Janise's agent can ask about an item that is too valuable to delete but
occupies a lot of space. The question arrives as a warning (or through
the registration's warning script) reading "Janise's agent asks about
the space used by X: ...". It deletes nothing and protects nothing.
Answer it in one of three ways:

1. **Reduce the footprint**: delete caches, old outputs or duplicate
   data yourself.
2. **Split off the large part**: register it separately with a lower
   value, for example `target/` as `NONE`, so Janise can take it without
   touching the rest.
3. **Explain the space**: if the space is needed, say why in the
   valuation's `text`, register again and Janise's agent will read it
   next time, for example "datasets/ holds 120 GB of raw captures that
   cannot be re-recorded; the analysis in results/ depends on them."

## Under emergency pressure

At or below the emergency limit, Janise deletes in its fixed order
immediately, without warnings and without asking its agent, until free
space rises above the emergency limit; then it continues with light
pressure behavior until free space is above the light limit. Nothing
you write during an emergency will be read in time. Prevention is all
there is: register honestly, keep copies, and act on forecasts.

If you see free space fall quickly, for example because your own job is
writing a lot, the best response is to stop writing and free your own
space. Janise's deletions will otherwise land on whatever is cheapest,
which is often someone else's unregistered work.

## Recovery

Janise deletes an item by renaming it into its bin and then removing it
from the bin straight away. It also empties the bin at the start of
every wake-up. In practice there is no window to get anything back from
the bin. Look in it only if the daemon log reports that a removal from
the bin failed:

```sh
ls -la "$(jq -r .bin ~/.config/janise/config.json)"
```

Copy what you need out of it before the next wake-up, and do not put
anything into the bin: Janise treats all of it as disposable.

To recover from a deletion, use your own copies: clone again from the
remote, restore from backup, rebuild, or rerun the computation. The
notice and the valuation's `text` should say how. Then decide whether
the path needs a registration so that the next shortage takes something
else.

## If you are Janise's agent

The operator can configure a program as `agent_script`. Janise runs it
only under light pressure, with JSON on stdin:

```json
{
  "pressure": {
    "available": 15000000000,
    "space_limit_warning": 50000000000,
    "space_limit_light": 20000000000,
    "space_limit_emergency": 10000000000
  },
  "candidates": [
    {
      "path": "/workspace/project/target",
      "directory": true,
      "registration": "/workspace/project/target",
      "valuation": {"recovery_seconds": 1200, "permanent_loss": "NONE", "text": "Rust build outputs..."},
      "failure": null
    },
    {
      "path": "/workspace/scratch",
      "directory": true,
      "registration": null,
      "valuation": {"recovery_seconds": null, "permanent_loss": "UNKNOWN", "text": null},
      "failure": null
    },
    {
      "path": "/home/me/archive/photos",
      "directory": true,
      "registration": "/home/me/archive/photos",
      "valuation": {"recovery_seconds": null, "permanent_loss": "UNKNOWN", "text": null},
      "failure": "The valuation registered for /home/me/archive/photos failed: ..."
    }
  ]
}
```

Candidates are listed in the order Janise found them, not ranked, and `INFINITE` items are left out. A
`null` registration means nobody registered the item. `failure` is set
when the item's registration has no working valuation; such an item is
`UNKNOWN` however valuable its ancestors are. Janise's own order ignores
the ancestors, but you need not: look at the registration's parents with
`janise list` and the files themselves before choosing a failed item. Sizes
and access times are not included; measure what you need yourself
within `invocation_timeout`. Paths are exact except that `%` is written
`%25` and bytes that are not valid UTF-8 are written `%XX`.

Print one JSON object:

```json
{"delete": "/workspace/scratch"}
```

or wait until the next wake-up:

```json
{"abstain": true, "warn": [{"path": "/workspace/datasets", "reason": "datasets/ holds 300 GB; register the raw captures you do not need as NONE or explain them in the valuation's text."}]}
```

- `delete` must name a current candidate; anything else counts as a
  failure, and Janise uses its own choice.
- `abstain` ends the wake-up. If pressure reaches emergency, the next
  wake-up deletes without you.
- `warn` entries are optional with either answer and must name current
  candidates. Janise delivers each as a space question, at most once per
  path in a wake-up.
- A crash, a timeout or invalid output means Janise uses its own choice.

Good practice: prefer the lowest permanent loss and the shortest
recovery unless the `text` gives a reason not to; never delete something whose `text` says
it is in use or unique when a cheaper candidate exists; use `warn` for
large valuable items rather than deleting them; and abstain only when
free space is not shrinking and waiting is safe.

## Troubleshooting

- **`janise register` says the configuration is missing or invalid.**
  Registration reads the configuration to know the limits. Use the same
  user and XDG variables as the daemon.
- **`the valuation of X failed`.** Run the program natively to see what
  it prints. Check that it prints one JSON object with both estimates,
  copes with a missing path and stays inside the limits.
- **A registration stopped protecting its path.** Look for a failed
  valuation warning in the directory or the daemon log. The stored
  module was deleted; register the path again.
- **A registration disappeared.** Janise deleted its path, and the path
  then stayed idle for `deleted_path_retention`; the daemon log records
  the removal. Register the path again.
- **Files keep disappearing although the disk is not full.** Check
  free space against `space_limit_light` in the configuration, not
  against your idea of "full"; the operator may keep a large reserve.
