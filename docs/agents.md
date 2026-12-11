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
   honest recovery time: build outputs, caches, downloads. Janise takes
   it first and leaves everything else alone.
2. **Register at the granularity where the cost changes**, so that the
   cheap parts of a valuable tree can go without the rest.
3. **Write valuation text worth reading**: what the data is, what
   losing it would actually cost, and exactly how it comes back.
   Janise's agent decides with it, and owners find it in every warning
   and deletion notice.
4. **Answer space questions** by shrinking, splitting or explaining
   large items.
5. **Value honestly in both directions.** Reserve high values for data
   that is really costly to lose, and `INFINITE` for what must never go.

## Getting oriented on a new machine

1. Check whether Janise is installed and running:

   ```sh
   command -v janise
   systemctl --user status janise    # if the operator uses the systemd unit
   ```

2. Read its configuration, a JSON file, by default
   `~/.config/janise/config.json` (or `$XDG_CONFIG_HOME/janise/config.json`).
   Note `root` (everything on that filesystem beneath it is managed),
   `bin`, the three space limits and `wake_up_interval`.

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
   specific registration lies inside it.

5. Find the large data you produce or look after, check whether a
   registration describes it, and look for messages Janise left:

   ```sh
   du -xh --max-depth=2 /path/to/your/work | sort -h | tail -20
   find /path/to/your/work -name 'JANISE_WARNING-*.md' -o -name 'JANISE_NOTISE.md'
   ```

## How Janise chooses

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

Everything beneath the root, except the bin and anything on another
filesystem, is made of **candidates**: whole subtrees that contain no
more specific registration. A directory with a registration somewhere
inside it is not deleted as a whole; Janise looks at its children
instead, so it can delete `/workspace/billing/target` without touching
the rest of `/workspace/billing`. Files and symlinks are deleted as
entries.

Each candidate takes the valuation of its nearest registered ancestor,
including itself. Without a registration it is `UNKNOWN` with an unknown
recovery time. Janise excludes `INFINITE` candidates and deletes the
rest in this order:

1. lower permanent loss first: `NONE`, `UNKNOWN`, `MINOR`, `MAJOR`,
   `CRITICAL`;
2. then shorter recovery time first, with unknown recovery last;
3. then the item accessed longest ago;
4. then the larger item;
5. then by path.

`NONE` loss with zero recovery seconds is the cheapest possible.
Janise deletes the first such item it finds in path order without
valuing the rest. Under light pressure, Janise's own agent may pick
any finite candidate instead, or decide to wait.

Janise runs valuations again before every decision, so each decision
sees what the previous deletions left.

### What the order means for you

Every unregistered item ranks as `UNKNOWN`, after `NONE` and before
everything valued `MINOR` or higher. Among `UNKNOWN` items Janise can only
compare access times and sizes: a 200 GB cache and the only copy of a
week's results look alike to it. A `NONE` registration on the largest
rebuildable data you have is the single most useful thing you can do: it
gives Janise a large, cheap target and keeps its deletions away from
everyone's undescribed work, including yours.

Values steer deletions; they do not create space. Janise frees the same
number of bytes whatever the values say, so overvaluing your data moves
the deletion onto someone else's, and if everything left is `INFINITE`,
Janise frees nothing and the disk fills up for everyone.

## Permanent loss and recovery time

| Level | Meaning | Typical example |
| --- | --- | --- |
| `NONE` | Nothing useful is lost for good; at most time to rebuild or fetch. | Build outputs, caches, downloads with a known source |
| `UNKNOWN` | The consequences cannot be assessed. Every unregistered item is `UNKNOWN`. | Anything nobody registered |
| `MINOR` | Limited lasting harm. | A checkout whose commits are all pushed, minus uncommitted edits |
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
without a registration it waits behind everyone's unregistered data.

### Register at the right granularity

A valuation runs once per registration and its answer applies to every
candidate the registration governs; it never learns which of them Janise
will take. So one registration should cover data whose loss costs the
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

1. **Reduce the footprint**: delete caches, old outputs or duplicate
   data yourself.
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

The text has two readers. Janise's agent reads it when it decides what
to delete and what to ask about. Owners read it later: Janise copies it
into every forecast warning and deletion notice about the items the
registration governs, after one sentence of its own about free space.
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
files are downloaded, whether a branch is pushed. Compare:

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

Everything below is a failure, after which Janise deletes the stored
module, warns, and treats everything the registration governs as
`UNKNOWN` until the path is registered again:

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

`src/bin/cache.rs` values build outputs. It lists the build profiles
present, so the text says what exactly would be deleted:

```rust
use serde_json::json;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let mut profiles: Vec<String> = std::fs::read_dir(&path)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    profiles.sort();
    let (recovery, text) = if profiles.is_empty() {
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

`src/bin/references.rs` values downloaded data. The loss is `NONE`, but
the text says what stops working until the data is back:

```rust
use serde_json::json;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let mut files: Vec<String> = std::fs::read_dir(&path)
        .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    files.sort();
    let (recovery, text) = if files.is_empty() {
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

`src/bin/checkout.rs` values a Git checkout by what it can see: a
checkout whose branch matches its remote-tracking branch is cheap to
replace, and one that does not may hold the only copy of some commits.
It reads Git's files directly, because a valuation cannot run `git`:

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
    if !path.exists() {
        return ("NONE", Some(0), "Nothing is checked out here yet.".into());
    }
    let git = path.join(".git");
    let Ok(head) = read_to_string(git.join("HEAD")) else {
        let text = "Billing service files without Git metadata: nothing shows which of \
                    them exist anywhere else, so assume they are the only copy.";
        return ("MAJOR", None, text.into());
    };
    let branch = head.trim().strip_prefix("ref: refs/heads/").unwrap_or("HEAD");
    let url = remote_url(&git);
    let local = commit(&git, &format!("refs/heads/{branch}"));
    let pushed = commit(&git, &format!("refs/remotes/origin/{branch}"));
    match (url, local, pushed) {
        (Some(url), Some(local), Some(pushed)) if local == pushed => ("MINOR", Some(1800), format!(
            "Checkout of the billing service from {url}, branch {branch} at {}, which \
             matches origin/{branch}: every commit is pushed. Deleting it loses only \
             uncommitted edits and untracked files, which this valuation does not inspect. \
             Recovery: git clone {url}, git switch {branch}, cargo build; about 30 minutes. \
             target/ is registered separately as a rebuildable cache.",
            short(&local)
        )),
        (url, local, _) => ("MAJOR", None, format!(
            "Checkout of the billing service ({}), branch {branch} at {}, which \
             origin/{branch} does not match: it may hold commits that exist nowhere else, \
             and they could not be recovered. Pushing the branch makes this checkout cheap \
             to delete.",
            url.map_or("no remote".into(), |u| format!("from {u}")),
            local.as_deref().map_or("an unreadable commit", short)
        )),
    }
}

fn commit(git: &Path, name: &str) -> Option<String> {
    if let Ok(id) = read_to_string(git.join(name)) {
        return Some(id.trim().to_string());
    }
    let packed = read_to_string(git.join("packed-refs")).ok()?;
    packed.lines().find_map(|line| line.strip_suffix(name)?.strip_suffix(' ').map(String::from))
}

fn remote_url(git: &Path) -> Option<String> {
    let config = read_to_string(git.join("config")).ok()?;
    let origin = config.split("[remote \"origin\"]").nth(1)?;
    let line = origin.lines().find(|l| l.trim_start().starts_with("url"))?;
    Some(line.split_once('=')?.1.trim().to_string())
}

fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}
```

`src/bin/results.rs` values experiment results. They are costly to
lose, and the text also says which part of their space is unused, so
Janise's agent can ask the owner to split it off:

```rust
use serde_json::json;
use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).expect("registered path");
    let path = Path::new(&path);
    let checkpoints = std::fs::read_dir(path.join("checkpoints")).map_or(0, |d| d.count());
    let answer = if !path.join("summary.csv").exists() {
        json!({"recovery_seconds": 0, "permanent_loss": "NONE",
               "text": "The learning-rate sweep has not written results here yet."})
    } else {
        json!({"recovery_seconds": 518400, "permanent_loss": "MAJOR", "text": format!(
            "Results of the six-day learning-rate sweep defined in sweep.json: summary.csv \
             and {checkpoints} checkpoints. This is the only copy, and every figure in the \
             paper draft is drawn from summary.csv. Recovery means rerunning the sweep, six \
             days on four GPUs, and the rerun will not reproduce the draft's exact numbers, \
             so the figures would have to be redone. Nearly all the space is checkpoints/; \
             only the best run's checkpoint, named in summary.csv, is still used.")})
    };
    println!("{answer}");
}
```

`src/bin/keep.rs` protects a path completely. Even here the text says
why and how large it is, so nobody has to guess what the protection
costs the machine:

```rust
fn main() {
    println!(
        r#"{{"permanent_loss": "INFINITE", "text": "Scanned customer contracts. The paper originals were shredded after scanning and no backup exists, so this is the only copy. About 200 MB; it does not grow."}}"#
    );
}
```

Try the logic natively first, then build for WASI and register:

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

With these registrations, a shortage costs the build outputs first,
then the downloaded references, then unregistered items, then the
checkout's entries and the sweep's results, and never the contracts.
The native run reads the real filesystem without the sandbox, so a
valuation that works natively can still fail under Janise, for example
by following an absolute symlink. Registration runs it under Janise and
catches that.

The results valuation leaves room for improvement that its own text
points out: its owner could register `checkpoints/` separately, so that
the unused checkpoints go before unregistered data while `summary.csv`
stays protected.

### Write valuations that stay true

Janise runs the valuation again before every decision, and values can
change as a tree is emptied. The checkout above is valued entry by entry
because `target/` inside it is registered separately. Once Janise
deletes the checkout's `.git`, the same program finds no Git metadata
and answers `MAJOR` with unknown recovery, so `src/` moves behind the
sweep's results to the end of the queue. That is the worst case answered
honestly: without `.git`, nothing shows that the sources exist
elsewhere.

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

When Janise deletes a directory, it recreates the directory holding only
`JANISE_NOTISE.md` (the spelling is intentional). The notice says why
this item went: free space was below the light limit, and its valuation
made it the cheapest item to lose. With a good valuation, it also says
what the data was and how to get it back. This is the notice Janise
wrote for the build outputs in a test with the registrations above:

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
notice reads the same, so there too the valuation's text is what
explains the choice. A directory holding only its notice counts as
already cleared. Once you put data back, it is an ordinary candidate
again; remove the notice when you are done with it. A deleted file gets
no notice; its directory's registration may still have a custom
notification script, and the operator may have a global one.

When the deleted path was registered, Janise keeps the registration for
`deleted_path_retention` (for example 10 days) after the path goes
idle, then removes it. The path is idle while it is missing or holds
only its notice. Putting anything at the path, deleting the notice, or
removing the notice's directory restarts that period, and registering
the path again keeps the registration for good. So if you rebuild a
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
janise register --path /workspace/billing --valuation checkout.wasm \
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
    "space_limit_warning": 50000000000,
    "space_limit_light": 20000000000,
    "space_limit_emergency": 10000000000
  },
  "candidates": [
    {
      "path": "/workspace/billing/target",
      "directory": true,
      "registration": "/workspace/billing/target",
      "valuation": {"recovery_seconds": 1200, "permanent_loss": "NONE", "text": "Cargo build outputs of the billing service checkout..."},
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

Candidates are listed in the order Janise found them, not ranked, and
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
{"abstain": true, "warn": [{"path": "/workspace/sweep", "reason": "/workspace/sweep takes 310 GB, 305 GB of it in 40 files under checkpoints/, and its valuation says only the best run's checkpoint is still used. Register checkpoints/ separately as NONE, or delete the unused checkpoints, and about 300 GB becomes free without risking summary.csv."}]}
```

- `delete` must name a current candidate; anything else counts as a
  failure, and Janise uses its own choice.
- `abstain` ends the wake-up. If pressure reaches emergency, the next
  wake-up deletes without you.
- `warn` entries are optional with either answer and must name current
  candidates. Janise delivers each as a space question, at most once per
  path in a wake-up.
- A crash, a timeout or invalid output means Janise uses its own choice.

Good practice:

- **Know the deficit.** Janise stops once free space reaches
  `space_limit_light`, so `space_limit_light - available` is roughly
  what you need to free. Measure the sizes of the cheapest candidates
  with `du -sxb`, within your time limit, and prefer one cheap candidate
  that covers the deficit over a series of small deletions that each
  disturb someone.
- **Read the text.** It may say that an item is in use today, that a
  cheaper part lives inside it, or that a recovery needs a person.
  Prefer the lowest permanent loss and the shortest recovery unless the
  text gives a reason not to.
- **Look at `UNKNOWN` items.** An old directory of logs may be cheaper
  than its rank suggests, and one holding unique-looking results may
  be costlier; choose accordingly and warn the second kind.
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
  immediately, without warnings and without asking its agent, until free
  space rises above the emergency limit; then it continues with light
  pressure behavior. Nothing written during an emergency is read in
  time. If your own job is filling the disk, stop writing and free your
  own space.
- There is no undo. Janise deletes an item by renaming it into its bin
  and then removing it from the bin straight away, and it empties the
  bin at the start of every wake-up. Recover from your own copies, as
  the notice and the valuation's text describe. Look in the bin only if
  the daemon log reports that a removal from the bin failed, copy what
  you need out before the next wake-up, and never put anything into it:

  ```sh
  ls -la "$(jq -r .bin ~/.config/janise/config.json)"
  ```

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
  free space against `space_limit_light` in the configuration, not
  against your idea of "full"; the operator may keep a large reserve.
