# Janise for AI agents

This guide is for an AI agent that works on a machine where Janise runs:
a coding agent, an assistant with a shell, or the program the operator
configured as Janise's own agent. It explains what Janise needs from
agents to keep the disk usable, how to describe your data so that Janise
reclaims space where it costs least, and how to read what Janise writes.
The [design](design.md) is the exact reference and the
[operating guide](operating.md) covers installation and configuration.

## What Janise is for

Janise keeps a shared disk usable. Disks fill up with data that is cheap
to lose: build outputs, dependency trees, downloads, logs, intermediate
files, forgotten scratch directories. When free space runs low, Janise
reclaims it by deleting whatever costs least to lose, one item at a
time, until enough space is free again.

Janise cannot see what data means. It learns what losing an item would
cost only from **registrations**: paths paired with a small program, a
**valuation**, that states the cost and explains it. The agents working
on the machine know what their data is, so Janise reclaims space as well
as they describe it. With good valuations, a shortage costs a rebuild
that nobody waits for. Without them, Janise ranks the data it knows
nothing about by access time and size, and the deletion lands on
whatever nobody described.

What helps most, roughly in order of the space it makes cheap to
reclaim:

1. **Register bulky data that comes back by itself as `NONE`**, with an
   honest recovery time: build outputs, caches, downloads. Janise's
   deterministic order takes these before data with higher permanent loss.
2. **Register at the granularity where the cost changes**, so that the
   cheap parts of a valuable tree can go without the rest.
3. **Write valuation text worth reading**: what the data is, what
   losing it would actually cost, and exactly how it comes back.
   Janise's agent decides with it, and owners find it in forecast
   warnings and deletion notices for successful finite valuations.
4. **Answer space questions** by shrinking, splitting or explaining
   large items.
5. **Value honestly in both directions.** Reserve high values for data
   that is really costly to lose, and `INFINITE` for what must never go.
6. **Share reusable data instead of building or downloading private
   copies.** A common cache or build can save many gigabytes per agent
   and avoid repeated recovery work. Look for opportunities to share
   before creating another large directory.

## Getting oriented on a new machine

1. Check whether Janise is installed and running:

   ```sh
   command -v janise
   systemctl --user status janise    # if the operator uses the systemd unit
   ```

2. Read its configuration, a JSON file, by default
   `~/.config/janise/config.json` (or `$XDG_CONFIG_HOME/janise/config.json`).
   Note `root` (the namespace Janise manages, including reachable mounts),
   the three space limits and `wake_up_interval`. Bins are automatic.

3. Compare free space with the limits. Janise measures the space
   available to unprivileged users on each reachable filesystem separately,
   which is what `df` shows as available. Check the filesystem holding
   your data, not just the configured root:

   ```sh
   df -B1 --output=avail /path/to/your/work
   ```

4. See what is registered, if you run as the user that runs Janise
   (with the same `XDG_CONFIG_HOME` and `XDG_DATA_HOME`):

   ```sh
   janise list
   ```

   Each registered path governs everything beneath it, unless a more
   specific registration lies inside it.

5. Find the large data you produce or look after, check whether a
   registration describes it, and look for messages Janise left:

   ```sh
   du -xh --max-depth=2 /path/to/your/work | sort -h | tail -20
   find /path/to/your/work -name 'JANISE_WARNING-*.md' -o -name 'JANISE_NOTISE.md'
   ```

## How Janise chooses

Janise wakes up every `wake_up_interval`, recovers recorded bins,
processes registration retention, discovers reachable mounts and measures
free space per filesystem. Mounts sharing storage share a budget. It
prepares bins for mounts with potentially reclaimable data and remeasures
space between deletion decisions. The following applies independently to
each filesystem:

| Free space | What Janise does |
| --- | --- |
| At or above `space_limit_warning` | No candidate discovery for collection, forecasts or deletion; bin housekeeping and registration retention still run. |
| Below the warning limit, at or above `space_limit_light` | Deletes nothing. It works out what it would delete first and, if that is a directory, warns it. |
| Below the light limit, above `space_limit_emergency` | Light pressure. Deletes one item at a time, warning each directory just before deleting it, until free space reaches the light limit again. Its own agent, if configured, may choose the item or wait. |
| At or below the emergency limit | Emergency. Deletes in its fixed order without prospective warnings or agent consultation, until free space rises again. |

To see what Janise would do at a wake-up now, run `janise run --dry`
as Janise's user. It changes no file contents or registry records and
prints predicted deletions and warnings with their reasons. It runs no
native hooks, including the configured agent: under light pressure it
reports that it would consult one and predicts deterministic choices
instead. Later choices estimate freed
space from apparent sizes separately per filesystem; valuations still read the real filesystem,
so the forecast is not an exact replay.

Janise discovers **candidates** beneath the root: whole subtrees that
contain no more specific registration or mount boundary. It never selects
the root itself, mount points or owned bins for collection. It considers
eligible candidates on the pressured filesystem, including distinct
mounts sharing its budget. Deletion never crosses a mount boundary. A directory with a
registration somewhere inside it is not deleted as a whole; Janise
looks at its children
instead, so it can delete `/workspace/billing/target` without touching
the rest of `/workspace/billing`. Files and symlinks are deleted as
entries.

Each candidate takes the valuation of its nearest registered ancestor,
including itself. Without a registration or with a failed valuation it
is `UNKNOWN` with an unknown recovery time. Janise excludes `INFINITE`
candidates and deletes the rest in this order:

1. lower permanent loss first: `NONE`, `UNKNOWN`, `MINOR`, `MAJOR`,
   `CRITICAL`;
2. then shorter recovery time first, with unknown recovery last;
3. then the item accessed longest ago;
4. then the larger item;
5. then by path.

`NONE` loss with zero recovery seconds is the cheapest possible.
Janise deletes the first such item it finds in path order without
valuing the rest for deterministic selection. Under light pressure,
Janise's own agent may pick any eligible finite candidate instead, or
decide to wait.

Janise runs valuations again before every decision, so each decision
sees what the previous deletions left.

### What the order means for you

Every unregistered item ranks as `UNKNOWN`, after `NONE` and before
everything valued `MINOR` or higher. For unregistered or failed-valuation
items, recovery time is unknown, so Janise compares access times, sizes
and paths. A 200 GB cache and the
only copy of a week's results have the same loss and recovery rank.
Explicit `UNKNOWN` valuations can also provide a recovery estimate.
A `NONE` registration on the largest rebuildable data you have is the single most useful thing you can do: it
gives Janise a large, cheap target and keeps its deletions away from
everyone's undescribed work, including yours.

Values steer deletions; they do not create space. The target free-space
threshold stays the same, but actual reclaimed bytes depend on candidate
size and eligibility. Overvaluing your data can shift deletion onto
someone else's, and if everything left is `INFINITE`, collection cannot
reclaim more space.

## Permanent loss and recovery time

| Level | Meaning | Typical example |
| --- | --- | --- |
| `NONE` | Nothing useful is lost for good; at most time to rebuild or fetch. | Build outputs, caches, downloads with a known source |
| `UNKNOWN` | The consequences cannot be assessed. Every unregistered item is `UNKNOWN`. | Anything nobody registered |
| `MINOR` | Limited lasting harm. | A disposable checkout with only small, expendable local edits |
| `MAJOR` | Significant work or functionality is lost. | Experiment results that took days to compute |
| `CRITICAL` | Severe lasting consequences. | The only copy of important data |
| `INFINITE` | Never delete. | Signed contracts, the system, Janise's own files |

`recovery_seconds` is the time it would take to restore the useful state
if that were needed: fetching, rebuilding and manual work. `0` means
nothing needs restoring; `null` means no estimate is possible, which is
not the same as zero. Estimate it from what you know, such as how long
the last clean build took. It orders items within a loss level, so a
padded estimate sends Janise to other people's caches first.

`UNKNOWN` is an honest answer for "I cannot tell", and Janise treats it
as only slightly worse than `NONE`. If losing something would actually
hurt, say so with `MINOR` or higher; if it would not, say `NONE`.

## Making space cheap to reclaim

### Register what comes back by itself

Most of the space on a busy machine is data that a known command
recreates: `target/`, `build/` and `dist/` directories, `node_modules/`
and virtual environments, package and model download caches, generated
fixtures, intermediate files of a pipeline whose inputs and code are
kept. Register each with a `NONE` valuation that names the command and
the time it takes. That is the space Janise should take first, and
without a registration it competes with everyone's other unregistered
data.

### Share reusable data across agents and workspaces

Sharing is one of the most useful ways to keep a busy machine from
running out of space in the first place. Before building or downloading
something large, check whether another workspace already has a
compatible copy. Prefer a common cache, a shared immutable artifact
directory, or a content-addressed store to many identical private
copies. Coordinate with the other agents or owners.

For example, Lean projects often have large compiled Mathlib
dependencies and other Lake build artifacts. Several worktrees using
the same Lean toolchain, dependency revisions and compatible build
settings can reuse the same compiled dependencies. Keep one complete
copy at a stable shared path and point the worktrees to it with
symlinks, or use the build system's supported cache mechanism. Keep
branch-specific outputs and mutable build state separate unless the
build system explicitly supports concurrent sharing. Do not link
arbitrary `.lake/build` directories together merely because they come
from the same repository. The same principle applies to Rust build
caches, package downloads, model weights, reference datasets and
generated indexes.

A symlink is cheap; a directory containing the actual data is not.
Hard links to immutable files or filesystem-supported copy-on-write
reflinks can also save space. Hard-linked files share writes, and
reflinks can consume more space as copies diverge. Verify compatibility,
coordinate writers and check that every consumer works before removing
its old copy. Do not replace other agents' data without their agreement.

Register the actual shared storage separately, with a valuation that
accounts for all consumers and the real cost of restoring it. Use NONE
for fully reproducible data, with an honest recovery time and text
explaining how to restore the shared copy and its consumers. If a
consumer cannot tolerate its disappearance, protect the shared data
accordingly. Register disposable references separately where needed:
losing a symlink does not delete its target, while losing the target
can break every symlink. Janise does not infer these dependencies.
Keep valuation programs aware that absolute symlinks are refused by
the read-only WASI sandbox; inspect or register the real target path
within the managed root rather than relying on an absolute link.

Measure actual storage savings on the affected filesystem. Removing a
symlink or one hard link generally does not free the referenced file's
data blocks; shared blocks are reclaimed only when no remaining copy
needs them.

### Register at the right granularity

A valuation runs at most once per registration per decision and its
answer applies to every candidate the registration governs; it never
learns which of them Janise will take. So one registration should cover data whose loss costs the
same. A checkout with a 40 GB `target/` beside its source should be two
registrations: the checkout as `MINOR` or `MAJOR`, and `target/` as
`NONE`. Then Janise can reclaim 40 GB for the price of a rebuild and
leave the source alone. The same goes for results with bulky
intermediate files, or a dataset with derived indexes beside raw data.

A registration inside another one also makes Janise consider the outer
registration's other entries one by one instead of as a whole, and it
makes every message precise: a notice for a split-off `target/` says
that build outputs went and how to rebuild them, not something general
about the whole checkout.

### Clean up after yourself

Delete scratch directories and intermediate files once you are done
with them, and remove warnings and notices you have dealt with. Space
you free yourself is space Janise does not have to take from anyone.

### Answering a space question

Janise's agent can ask about an item that is too valuable to delete as a
whole but occupies a lot of space. The question arrives as a warning (or
through the registration's warning script) reading "Janise's agent asks
about the space used by X: ...". It deletes nothing and protects
nothing. Answer it in one of three ways:

1. **Reduce the footprint**: delete caches or old outputs, or consolidate
   compatible duplicate data into shared builds or caches.
2. **Split off the large part**: register it separately with the value
   it really has, for example unused checkpoints as `NONE`, so Janise
   can take it without touching the rest.
3. **Explain the space**: if the space is needed, say why in the
   valuation's `text` and register again. Janise's agent reads it at
   the next decision.

## Writing a valuation

A valuation is a WebAssembly program for WASI preview 1. Janise runs it
with the registered path as its only argument. It can read, but not
change, anything beneath the configured root, which appears at its own
absolute path. Absolute symlinks are refused, and so is any path that
leaves the root. It has no environment variables, no stdin and no
network, and it cannot start programs. It must print exactly one JSON
object on stdout:

```json
{"recovery_seconds": 1200, "permanent_loss": "NONE", "text": "..."}
```

or, to protect the path completely:

```json
{"permanent_loss": "INFINITE", "text": "..."}
```

Both `recovery_seconds` and `permanent_loss` are required for a finite
valuation. `text` is optional, but it is where most of a valuation's
usefulness lies. Other fields are ignored.

### What the text is for

For successful finite valuations the text has two readers. Janise's
agent reads it when it decides what to delete and what to ask about.
Owners read it later: Janise copies it into prospective warnings and
deletion notices about the items the registration governs, after its
own explanation about free space and valuation rank.
When Janise deletes your data, the text is the note left in its place.

Good text says:

- **What the data is**: what produced it, what it is for, who uses it.
- **What deleting it would actually cost**: what breaks and until when,
  and what is lost for good.
- **How recovery actually goes**: the commands, sources, prerequisites
  and duration, specific enough to follow without you.
- **What occupies the space and why it is kept**, so Janise's agent can
  tell a needed giant from a forgotten one.
- **What the valuation could not check.**

The valuation runs again before every decision, so the text can report
the state it reads at that moment: which build profiles exist, which
files are downloaded, whether local Git references match. Compare:

- Weak: "build cache". It tells nobody whether anything depends on it
  or how to get it back.
- Strong: "Cargo build outputs of the billing service checkout (debug,
  release). `cargo build` and `cargo test` produce them from the
  committed sources and the crates.io cache in ~/.cargo, and only the
  next build reads them. Deleting them loses nothing: the next build
  recreates them, about 20 minutes for clean debug and release builds on
  this machine, and nobody has to do anything by hand. Most of the space
  is compiled dependencies and incremental compilation state."

### Limits and failure

Everything below is a valuation failure. During ordinary collection
Janise deletes the stored module, warns, and treats everything the
registration governs as `UNKNOWN` until the path is registered again.
During registration the same failures reject the proposed registration:

- a crash or nonzero exit;
- output that is not one valid JSON object;
- more than `valuation_instruction_limit` units of work;
- more than `valuation_memory_limit` of memory;
- more than `output_limit` bytes of output;
- running longer than `invocation_timeout`, even when only the machine
  was slow.

So keep valuations small: read a few files and directory listings, not
whole trees; handle a missing path and unreadable files without
crashing; and print exactly one JSON object and nothing else.

### Example: valuations for a shared research machine

These five valuations describe a machine with a service checkout, its
build outputs, downloaded reference data, experiment results and
irreplaceable documents. Make a small crate with one binary per
valuation:

```toml
# Cargo.toml
[package]
name = "valuations"
version = "0.1.0"
edition = "2024"

[dependencies]
serde_json = "1"

[profile.release]
opt-level = "s"
```

`src/bin/cache.rs` values a directory the owner reserves exclusively for
rebuildable build outputs, not unique artifacts or running services.
It lists the entries present, so the text says what would be deleted:

```rust
use serde_json::json;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let entries = std::fs::read_dir(&path).and_then(|d| {
        d.map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<Vec<_>>>()
    });
    let (empty, mut profiles) = match entries {
        Ok(names) => (names.is_empty(), names),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (true, vec![]),
        Err(_) => (false, vec!["entries could not be listed".into()]),
    };
    profiles.sort();
    let (recovery, text) = if empty {
        (0, "Cargo's build output directory for the billing service; nothing is built yet.".to_string())
    } else {
        (1200, format!(
            "Cargo build outputs of the billing service checkout ({}). `cargo build` and \
             `cargo test` produce them from the committed sources and the crates.io cache \
             in ~/.cargo, and only the next build reads them. Deleting them loses nothing: \
             the next build recreates them, about 20 minutes for clean debug and release \
             builds on this machine, and nobody has to do anything by hand. Most of the \
             space is compiled dependencies and incremental compilation state.",
            profiles.join(", ")
        ))
    };
    let answer = json!({"recovery_seconds": recovery, "permanent_loss": "NONE", "text": text});
    println!("{answer}");
}
```

`src/bin/references.rs` values a directory reserved for downloads with
an independently retained, verified source. The loss is `NONE`, but
the text says what stops working until the data is back:

```rust
use serde_json::json;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let entries = std::fs::read_dir(&path).and_then(|d| {
        d.map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<Vec<_>>>()
    });
    let (empty, mut files) = match entries {
        Ok(names) => (names.is_empty(), names),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (true, vec![]),
        Err(_) => (false, vec!["entries could not be listed".into()]),
    };
    files.sort();
    let (recovery, text) = if empty {
        (0, "Reference genomes for the assembly pipeline; none are downloaded yet.".to_string())
    } else {
        (2400, format!(
            "Reference genomes and aligner indexes downloaded from NCBI for the assembly \
             pipeline: {}. Nothing here is edited locally. If they are deleted, pipeline \
             runs fail at their first step until someone runs scripts/fetch-references.sh \
             from the pipeline repository, which downloads them again in about 40 minutes \
             and checks them against the committed checksums, so the new copy is identical. \
             The space is uncompressed FASTA files and their indexes.",
            files.join(", ")
        ))
    };
    let answer = json!({"recovery_seconds": recovery, "permanent_loss": "NONE", "text": text});
    println!("{answer}");
}
```

`src/bin/checkout.rs` values one particular billing checkout under an
owner-defined policy: only its current `main` branch may hold valuable
local commits; other refs, stashes, reflogs, untracked files and edits
contain no important unique work (at most small expendable edits).
The owner also ensures that the designated remote retains previously
fetched commits. These are assumptions about this checkout, not facts
the program verifies. Matching local remote-tracking refs is evidence
of a previously observed remote state, not a live remote check.
The valuation cannot run Git or inspect the network.

For an ordinary working checkout without those guarantees, value it
conservatively, for example `MAJOR` with null recovery and text explaining
the unverified local work, until the owner establishes what can actually
be recovered. This example uses loose or packed refs for a known branch
and remote, rather than attempting to implement Git.

```rust
use serde_json::json;
use std::fs::read_to_string;
use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let (loss, recovery, text) = value(Path::new(&path));
    let answer = json!({"recovery_seconds": recovery, "permanent_loss": loss, "text": text});
    println!("{answer}");
}

fn value(path: &Path) -> (&'static str, Option<u64>, String) {
    if matches!(std::fs::symlink_metadata(path), Err(e)
        if e.kind() == std::io::ErrorKind::NotFound)
    {
        return ("NONE", Some(0), "Nothing is checked out here yet.".into());
    }
    let git = path.join(".git");
    let head = read_to_string(git.join("HEAD")).ok();
    let local = commit(&git, "refs/heads/main");
    let observed = commit(&git, "refs/remotes/origin/main");
    match (head, local, observed) {
        (Some(head), Some(local), Some(observed))
            if head.trim() == "ref: refs/heads/main" && local == observed =>
        {
            ("MINOR", Some(1800), format!(
                "Billing service checkout from https://example.org/billing.git, main at {}. \
                 Local origin/main matches; the owner guarantees remote retention and \
                 no valuable unique work outside this branch's commits. Small expendable \
                 edits may be lost. Recovery: clone that remote, check out commit {}, \
                 and run cargo build; about 30 minutes. target/ is registered separately.",
                local, local
            ))
        }
        _ => ("MAJOR", None,
              "Billing service checkout: main's local and remote-tracking refs could not \
               be confirmed equal. Unique commits or files may remain. Verify and push \
               the work before treating the checkout as cheap to delete.".into()),
    }
}

fn commit(git: &Path, name: &str) -> Option<String> {
    let reference = match read_to_string(git.join(name)) {
        Ok(id) => id.trim().to_string(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let packed = read_to_string(git.join("packed-refs")).ok()?;
            packed.lines().find_map(|line| {
                let (id, reference) = line.split_once(' ')?;
                (reference == name).then(|| id.to_string())
            })?
        }
        Err(_) => return None,
    };
    // Accept ordinary SHA-1 or SHA-256 object IDs, not empty or symbolic refs.
    (matches!(reference.len(), 40 | 64) && reference.bytes().all(|b| b.is_ascii_hexdigit()))
        .then_some(reference)
}
```

`src/bin/results.rs` values experiment results. They are costly to
lose, and the text describes which data is needed after completion, so
Janise's agent can ask the owner to identify and split off unused data:

```rust
use serde_json::json;
use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let path = Path::new(&path);
    let empty = match std::fs::read_dir(path) {
        Ok(mut entries) => entries.next().is_none(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        Err(_) => false,
    };
    let answer = if empty {
        json!({"recovery_seconds": 0, "permanent_loss": "NONE",
               "text": "No results are present in the sweep output directory."})
    } else {
        json!({"recovery_seconds": 518400, "permanent_loss": "MAJOR", "text":
            "Outputs of the six-day learning-rate sweep defined in sweep.json. \
             Even before summary.csv exists, checkpoints and intermediate results \
             may represent days of work. This is the only copy; recovery may require \
             rerunning six days on four GPUs and cannot guarantee identical numbers. \
             After completion, the paper draft uses summary.csv and the best run's \
             checkpoint. The owner can identify and separate unused checkpoints."})
    };
    println!("{answer}");
}
```

`src/bin/keep.rs` protects a path completely unless overridden by a
nested registration. Its text documents the owner's rationale and
footprint. Janise's agent does not receive infinite candidates, so this
text is not a way to negotiate their space through the agent:

```rust
fn main() {
    println!(
        r#"{{"permanent_loss": "INFINITE", "text": "Scanned customer contracts. The paper originals were shredded after scanning and no backup exists, so this is the only copy. About 200 MB; it does not grow."}}"#
    );
}
```

Replace the example billing URL and assumptions with the actual
checkout's recovery information. Try the logic natively first, then
build for WASI and register:

```sh
cargo run --bin checkout -- /workspace/billing
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
W=target/wasm32-wasip1/release
janise register --path /workspace/billing --valuation $W/checkout.wasm
janise register --path /workspace/billing/target --valuation $W/cache.wasm
janise register --path /data/references --valuation $W/references.wasm
janise register --path /workspace/sweep --valuation $W/results.wasm
janise register --path /srv/contracts --valuation $W/keep.wasm
```

With these registrations and nonempty example data, deterministic
collection takes build outputs first, then downloaded references, then
unregistered items. When the checkout's refs match under the stated
assumptions its entries rank before the sweep; if the refs stop matching
its valuation becomes `MAJOR` with unknown recovery. The contracts
remain ineligible.
The native run reads the real filesystem without the sandbox, so a
valuation that works natively can still fail under Janise, for example
by following an absolute symlink. Registration runs it under Janise and
catches that.

The results valuation leaves room for improvement that its own text
points out: after identifying truly unused checkpoints, the owner could
move them to an `unused-checkpoints/` subtree and register that subtree
as `NONE`, or register only the unused checkpoints individually. Keep
the best checkpoint and `summary.csv` under their existing `MAJOR`
valuation. Do not mark all of `checkpoints/` disposable while it holds
needed data.

### Write valuations that stay true

Janise runs the valuation again before every decision, and values can
change as a tree is emptied. The checkout above is valued entry by entry
because `target/` inside it is registered separately. Once Janise
deletes the checkout's `.git`, the same program finds no Git metadata
and answers `MAJOR` with unknown recovery, so `src/` moves behind the
sweep's results in deterministic order. This is a conservative answer:
without `.git`, the valuation no longer has its local evidence of
recoverability.

Rules of thumb:

- When the valuation cannot see something that matters, answer the
  worst case and say in `text` what would make the data cheaper, such as
  pushing a branch.
- Base values on evidence that stays true after the cheap parts of the
  tree are gone.
- Keep valuations fast and small, well inside the limits on a loaded
  machine.

## Reading what Janise tells you

Every message Janise writes is one sentence of its own followed by
somebody's explanation:

| Message | Janise's sentence | Followed by |
| --- | --- | --- |
| Forecast warning | "Janise may delete X soon ..." with the limits | the governing valuation's loss, recovery time and `text` |
| Deletion notice | "Janise deleted X because only N bytes were available ..." | the governing valuation's loss, recovery time and `text` |
| Failed valuation | "The valuation registered for X failed: ..." | the failure itself |
| Space question | "Janise's agent asks about the space used by X: ..." | the agent's reason |

So a message is only as useful as the valuation text or agent reason
behind it. The operator can replace the default files with custom
scripts, so a registration may deliver the same text somewhere else,
such as chat or email.

### Warning files

A warning is a Markdown file in the directory concerned, named
`JANISE_WARNING-<16 hex digits>.md`. A forecast for the build outputs
registered above reads:

```markdown
# Janise warning

Date: 2026-12-11T06:35:14Z

Janise may delete /workspace/billing/target soon if free space on / stays low: it is below 50000000000 bytes, and Janise deletes below 20000000000 bytes. The valuation registered for /workspace/billing/target expects NONE permanent loss and recovery in 1200 seconds. Cargo build outputs of the billing service checkout (debug, release). `cargo build` and `cargo test` produce them from the committed sources and the crates.io cache in ~/.cargo, and only the next build reads them. Deleting them loses nothing: the next build recreates them, about 20 minutes for clean debug and release builds on this machine, and nobody has to do anything by hand. Most of the space is compiled dependencies and incremental compilation state.
```

A forecast names the item Janise would take next and is written while
free space is still between the warning and light limits; that is the
time to act. Under light pressure the selected directory is warned and
deleted in the same wake-up, so its own warning goes with it.

The date is UTC. Each distinct message gets its own file, so warnings
accumulate; a repeated message does not create a new file and keeps its
first date. Janise does not tidy warning files away, so remove them
once you have dealt with them. They are ordinary files, so collection
can delete one, or the directory that holds it, like any other content.
A warning about a file is written into the file's directory. A failed
valuation's warning means the registration's stored program was deleted
and everything it governs counts as `UNKNOWN`, even under an `INFINITE`
ancestor, until you fix the program and register the path again.

### Deletion notices

By default, when Janise deletes a directory it recreates the directory
holding only `JANISE_NOTISE.md` (the spelling is intentional). A custom
notification script replaces this default. The notice records the free
space below the light limit and the chosen item's effective valuation;
the agent may have chosen a different item than the deterministic order. With a good valuation, it also says
what the data was and how to get it back. This is an example notice for the build outputs, based on a test
with these registrations:

```markdown
# Deleted by Janise

Janise deleted /workspace/billing/target because only 14203817984 bytes were available on /, below the light limit of 20000000000 bytes. The valuation registered for /workspace/billing/target expects NONE permanent loss and recovery in 1200 seconds. Cargo build outputs of the billing service checkout (debug, release). `cargo build` and `cargo test` produce them from the committed sources and the crates.io cache in ~/.cargo, and only the next build reads them. Deleting them loses nothing: the next build recreates them, about 20 minutes for clean debug and release builds on this machine, and nobody has to do anything by hand. Most of the space is compiled dependencies and incremental compilation state.
```

And this is the notice for an unregistered scratch directory in the
same test. Nobody described it, so the notice cannot say what was lost:

```markdown
# Deleted by Janise

Janise deleted /workspace/scratch because only 17855307776 bytes were available on /, below the light limit of 20000000000 bytes. No registration applies to it, so its permanent loss is UNKNOWN and its recovery time unknown.
```

When Janise's agent chose the item instead of Janise's own order, the
notice reads the same: the valuation's text describes the item and its
loss, not necessarily the agent's reasoning. A directory holding only its notice counts as
already cleared. Once you put data back, it is an ordinary candidate
again; remove the notice when you are done with it. A deleted file gets
no notice; its directory's registration may still have a custom
notification script, and the operator may have a global one.

When the deleted path was registered, Janise keeps the registration for
`deleted_path_retention` (for example 10 days) after the path goes
idle, then removes it. The path is idle while it is missing or holds
only its notice. Observed activity, or a change between idle forms,
restarts that period, and registering the path again cancels the
current retention clock. So if you rebuild a
deleted registered directory, its registration keeps applying; if you
abandon it, the registration disappears on its own. `janise list` marks
such a registration `deleted, idle since: ...`.

### The daemon's log

The daemon logs each warning and deletion, so with the systemd unit
you can read the full history:

```sh
journalctl --user -u janise --since today
```

## Registering a path

Registration needs the operator's Janise setup: you must run as the user
whose `XDG_CONFIG_HOME` and `XDG_DATA_HOME` hold Janise's configuration
and registry, and the configuration must exist.

```sh
janise register --path /workspace/billing --valuation checkout.wasm
```

- `--path` and `--valuation` are required. `--warning-script`,
  `--notification-script` is optional. Put any descriptive information
  about the path in the valuation’s `text` field.
- To nominate one descendant, return its relative `subpath`. Use `"."`
  or omit it to nominate the whole item. Recovery and loss describe only
  the nominated target. Janise checks the regular boundaries before
  considering it for deletion.
- Janise copies the module and scripts into its own store, so later
  changes to your files have no effect. To change anything, register the
  same path again; that replaces the old registration.
- Janise runs the valuation once on the path, under the configured
  limits. If it fails in any way, registration fails, prints the reason
  and records nothing; the old registration, if any, stays. Success
  prints nothing.
- The path need not exist yet. Your valuation runs on it all the same,
  so it must cope with a missing path. Registering a build directory
  before the first build is a good habit.
- `janise unregister --path /workspace/billing` removes a registration.
  `janise list` shows them all.
- Register only what is yours or what you were asked to look after.

A warning script receives the directory and the reason as its two
arguments. A notification script receives the deleted path and the
reason. Both run with the root as working directory and must finish
within `invocation_timeout`. A notification script replaces the default
notice, so it is the place to deliver the reason where the owner will
see it, such as a chat channel.

## If you are Janise's agent

The operator can configure a program as `agent_script`. Janise runs it
only under light pressure. Your job is to reclaim the space Janise needs
at the lowest real cost, and to get owners to make more space cheap to
reclaim. Janise's own order ranks by valuations and measures nothing it
can avoid; you can look closer. You receive JSON on stdin:

```json
{
  "pressure": {
    "available": 15000000000,
    "available_on": "/workspace",
    "space_limit_warning": 50000000000,
    "space_limit_light": 20000000000,
    "space_limit_emergency": 10000000000
  },
  "candidates": [
    {
      "path": "/workspace/billing/target",
      "mount": "/workspace",
      "directory": true,
      "registration": "/workspace/billing/target",
      "valuation": {"recovery_seconds": 1200, "permanent_loss": "NONE", "text": "Cargo build outputs of the billing service checkout..."},
      "failure": null
    },
    {
      "path": "/workspace/scratch",
      "mount": "/workspace",
      "directory": true,
      "registration": null,
      "valuation": {"recovery_seconds": null, "permanent_loss": "UNKNOWN", "text": null},
      "failure": null
    },
    {
      "path": "/home/me/archive/photos",
      "mount": "/home/me",
      "directory": true,
      "registration": "/home/me/archive/photos",
      "valuation": {"recovery_seconds": null, "permanent_loss": "UNKNOWN", "text": null},
      "failure": "The valuation registered for /home/me/archive/photos failed: ..."
    },
    {
      "path": "/workspace/sweep",
      "mount": "/workspace",
      "directory": true,
      "registration": "/workspace/sweep",
      "valuation": {"recovery_seconds": 518400, "permanent_loss": "MAJOR", "text": "Completed sweep; summary.csv and best checkpoint are needed."},
      "failure": null
    }
  ]
}
```

All candidates belong to the current filesystem's pressure budget;
`available_on` identifies the measured mount and `mount` identifies each
candidate's rename boundary. Candidates are not ranked, and
`INFINITE` items are left out. A `null` registration means nobody
registered the item. `failure` is set when the item's registration has
no working valuation; such an item is `UNKNOWN` however valuable its
ancestors are. Janise's own order ignores the ancestors, but you need
not: look at the registration's parents with `janise list` and the
files themselves before choosing a failed item. Sizes and access times
are not included; measure what you need yourself within
`invocation_timeout`. Paths are exact except that `%` is written `%25`
and bytes that are not valid UTF-8 are written `%XX`.

Print one JSON object:

```json
{"delete": "/workspace/billing/target"}
```

or wait until the next wake-up:

```json
{"abstain": true, "warn": [{"path": "/workspace/sweep", "reason": "/workspace/sweep takes 310 GB, 305 GB of it in 40 files under checkpoints/, and its valuation says only the best run's checkpoint is still used. After confirming the needed checkpoint, move the unused checkpoints into unused-checkpoints/ and register that subtree as NONE, or delete only the unused checkpoints. This may free about 300 GB while preserving the best checkpoint and summary.csv."}]}
```

- `delete` must name a current candidate; anything else counts as a
  failure, and Janise uses its own choice.
- `abstain` ends collection for the current filesystem in this wake-up.
  Other filesystems remain independent. If pressure reaches emergency,
  the next wake-up deletes without you on that filesystem.
- `warn` entries are optional with either answer and must name current
  candidates. Janise delivers each as a space question, at most once per
  path in a wake-up.
- A crash, a timeout or invalid output means Janise uses its own choice.

Good practice:

- **Know the deficit.** Janise stops once free space reaches
  `space_limit_light`, so `space_limit_light - available` is roughly
  what you need to free. Estimate allocated bytes of the cheapest candidates with
  `du -sx -B1` (not `du -b`, which reports apparent size), within your
  time limit. Shared blocks, links and filesystem behavior can make
  actual freed bytes differ. Prefer one cheap candidate
  that covers the deficit over a series of small deletions that each
  disturb someone.
- **Read the text.** It may say that an item is in use today, that a
  cheaper part lives inside it, or that a recovery needs a person.
  Prefer the lowest permanent loss and the shortest recovery unless the
  text gives a reason not to.
- **Look at `UNKNOWN` items.** An old directory of logs may be cheaper
  than its rank suggests, and one holding unique-looking results may
  be costlier; choose accordingly and warn the second kind.
- **Look for reusable copies.** When several owners keep equivalent
  builds or downloads, suggest a shared cache or artifact directory
  and compatible symlinks instead of repeatedly deleting and rebuilding
  identical data. Account for all consumers when assessing its value.
- **Ask specific questions.** Use `warn` for large valuable items. Say
  what you measured, which part looks reclaimable and what the owner
  can do. The owner's answer, a split registration or better text,
  makes every later decision cheaper.
- **Abstain only when waiting is safe**: free space is not shrinking and
  is well above the emergency limit.

## Limits worth knowing

- `INFINITE` excludes everything beneath the path except nested
  registrations. Anyone who registers a path inside yours with a lower
  value makes that part deletable.
- A valuation that fails is deleted, and the path counts as `UNKNOWN`
  until it is registered again, even inside an `INFINITE` registration.
  Check for failure warnings and keep valuations simple.
- At or below the emergency limit, Janise deletes in its fixed order
  immediately, without prospective warnings and without asking its agent, until free
  space rises above the emergency limit; then it continues with light
  pressure behavior. Nothing written during an emergency is read in
  time. If your own job is filling the disk, stop writing and free your
  own space.
- There is no undo. Janise deletes an item by renaming it into its bin
  and then removing it from the bin straight away, and it empties the
  recorded bins at the start of every wake-up. Bins are placed automatically
  within mounts and can also be siblings of selected candidates. Recover
  from your own copies, as the notice and the valuation's text describe.
  If the daemon log reports removal from a bin failed, copy what you need
  out before the next wake-up, and never put anything into a bin.

- A valuation can be wrong. For work that matters, a copy elsewhere
  (committed and pushed, or outside the managed filesystem) is the only
  protection that survives every mistake.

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
  free space on the filesystem holding those files against `space_limit_light`
  in the configuration, not
  against your idea of "full"; the operator may keep a large reserve.
