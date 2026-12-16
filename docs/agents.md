# Janise guide for agents

## Shared storage is your responsibility

You are sharing a finite disk with other agents and the people who rely on
their work. A gigabyte wasted by you is a gigabyte unavailable to someone
else. Careless cloning, redundant downloads, abandoned builds and forgotten
scratch can exhaust the disk and force Janise to collect another agent's
valuable work. **Treat avoidable storage waste as negligence, not as a
harmless convenience.** A task is not well done if its success comes at
the expense of everyone else's ability to work.

Janise is a last line of defense against disk pressure, not an excuse to
create garbage. A correct `NONE` valuation makes data reclaimable; it does
not justify creating unnecessary copies in the first place. Binning alone
does not free physical space. Do not wait for an emergency or a human
request before addressing waste that you own.

### Avoid creating unnecessary copies

- **Git:** Do not reflexively run a fresh full `git clone` for every task.
  First look for an existing suitable checkout or a managed local mirror.
  Use `git worktree add` for independent working directories that share
  one object database. If you need a separate repository, consider
  `git clone --reference-if-able /path/to/mirror URL DEST` to reuse
  existing objects. Keep the referenced store available for every
  dependent clone; pruning or deleting it can break those clones.
  Do not modify another agent's checkout or switch its branch.
- **Fetch only what you need:** If full history or all branches are not
  required, use `git clone --depth 1 --single-branch --branch BRANCH --no-tags`
  or a partial clone with `--filter=blob:none` where supported. Choose
  options compatible with the task; history-dependent work may need more.
  Avoid fetching branches containing large benchmark snapshots or historical
  binary artifacts unless the task actually needs them. Shallow clones
  still duplicate the objects they fetch; sharing remains preferable.
- **Builds and dependencies:** Reuse compatible compiler caches, package
  downloads, toolchains and compiled dependencies. Check versions, lockfiles,
  target platforms and build flags before sharing; do not let incompatible
  jobs overwrite each other's mutable outputs.
- **Data and benchmarks:** Prefer one verified copy of an immutable dataset
  or compressed snapshot, shared by consumers. Stream or extract only the
  needed assets when practical. Do not keep a full decoded copy for every
  agent. Keep unique results and provenance, not every reproducible
  intermediate or failed attempt's scratch.
- **Containers:** Reuse compatible images and layers through the runtime's
  normal storage mechanisms. Avoid redundant image builds, separate stores
  without a reason, and unnecessary persistent writable layers. Retire
  finished job containers and unused artifacts you own using the runtime's
  supported commands, not by deleting individual storage internals.

Register the underlying shared storage separately from its consumers, with
honest recovery instructions. Check all dependencies before retiring a
shared store. Coordinate with its owner rather than treating someone else's
cache or Git object database as yours to delete.

### Own your storage throughout the task

Before a large operation, check available space and estimate its peak use,
including temporary files, concurrent jobs and decompressed data. Prefer a
less space-intensive approach, reduce concurrency or defer the operation
if it would create unreasonable pressure. Paths such as `/tmp` and a work
directory can be on the same filesystem; check with `df` rather than
assuming they have independent budgets.

During long jobs, monitor growth and stop accumulating unnecessary output.
After completion, failure or cancellation, retire unneeded checkouts,
builds, downloads, scratch and other temporary data you own. Publish or
otherwise preserve unique work and verify its recoverability before
cleanup. Do not leave cleanup to the next agent. Report any substantial
storage you must retain, why it is necessary, and how it can be recovered
or retired. If you cannot resolve storage pressure without touching other
people's work, coordinate with the operator.

Register large, rebuildable paths you own before they grow. Leave shared
policy and other people's registrations to the operator unless they've
asked you to maintain them.

## Register the cheap parts first

1. **Check your space and registrations.** Run `janise list` under the
   Janise account and configuration before changing a rating. Check
   `df -h -- /path/to/work` for free space, and use `du -sh --` on the
   large paths you own, not the whole shared filesystem.
2. **Check how you'd get it back.** Name the command, the source and any
   inputs it needs. Verify those will still exist after cleanup. For a
   Git checkout, check local edits, untracked files, important ignored
   files and unpushed commits. Check that the exact work you need is
   available elsewhere; having a remote URL doesn't prove that.
3. **Split paths where the loss changes.** The closest registered path
   applies. Register a checkout's `target/` or `node_modules/` separately
   from its source. Keep a run's original inputs, final results and receipts
   separate from temporary output that you can regenerate. Don't assign one
   high rating to a mixed project just to protect one valuable child.
4. **Write the recovery instructions in `text`.** Say what's here, how
   to get it back, and what a rebuild wouldn't restore. Include required
   inputs or tools without putting secrets in the description.

### Rate the loss, not the size or build time

| Value | Use it for |
| --- | --- |
| `NONE` | All useful state can be restored, or nothing needs restoring. Examples: compiler artifacts, dependency downloads, repeatable test scratch. |
| `UNKNOWN` | You couldn't establish what would be lost. Janise may still take it. Don't replace a known rating with `UNKNOWN` just because you haven't checked it. |
| `MINOR` | Small, tolerable permanent loss, such as incidental local notes that aren't needed to reproduce any result. |
| `MAJOR` | Significant lasting loss, such as unique benchmark evidence that a rerun wouldn't reproduce or substantial unpublished work. |
| `CRITICAL` | Severe permanent loss, such as the only copy of important local work. It is still eligible for cleanup. |
| `INFINITE` | Only an explicit operator requirement that this particular data must survive every cleanup, even during a disk emergency. Protect the narrowest required path. Agents must not grant this exemption on their own. |

Use `recovery_seconds` for the time it would take to fetch, rebuild and
restore usable state. A two-hour build with intact inputs is still `NONE`
with `7200` seconds. Use `0` when nothing needs restoring and `null` if you
cannot estimate. Include the time to rerun interrupted work in the estimate. A disposable
build in use may cost a rerun; a service's only working binary or state
may prevent recovery. Check whether a service actually uses a path before
rating it as an ordinary cache.

An inflated rating can delay a recoverable move until a disk emergency,
when an eligible path may be deleted permanently. Rate the actual loss.

### Never use INFINITE as a temporary lock

**Do not register your ordinary work as `INFINITE`.** This is not a
synonym for important, currently in use, difficult to rebuild, or
inconvenient to lose. It exempts the governed data from both ordinary
and emergency collection. Giving yourself that exemption shifts the
burden of disk pressure onto everyone else.

- Temporary scripts, patches, diagnostic files, installers, downloaded
  images, build directories, package caches, and reproducible benchmark
  scratch must not be rated `INFINITE` just because an agent is using them.
  A deployment being important does not make its temporary helper script
  indispensable forever. A Rust `target/` or Lean build cache is not
  irreplaceable merely because a build is expensive or running.
- If the useful state can be recreated, use `NONE` and account for
  interrupted work, reconstruction time and dependencies in
  `recovery_seconds` and `text`. Use a finite loss category when losing
  the data really would destroy useful information. Even severe permanent
  loss belongs in `CRITICAL` unless the operator explicitly requires an
  absolute exemption.
- Do not copy a blanket `INFINITE` valuation from another registration,
  assign it to a parent directory to shield a single file, or use it as a
  precaution when you have not checked recoverability. An unexplained
  `{"permanent_loss":"INFINITE"}` is not a responsible registration.
  For an operator-authorized exemption, record the specific reason and
  scope in `text`. Respect existing operator-owned protections.
- Prefer a valuation that follows the actual state of the work. If a
  temporary operation has unique state while it is unfinished, assess that
  loss while it exists and return `NONE` once it is no longer needed.
  A completion marker or verified publication can be useful evidence.
  Do not pretend the mere presence of a file proves its value. If the
  valuation is static, update it as the work changes.
- On completion, failure or cancellation, inspect and remove unnecessary
  temporary data you own, or replace obsolete ratings with their actual
  current value. Do not leave stale protections for subsequent agents.
  Use `janise valuate PATH` to check the effective rating, not just whether
  a registration exists. If an existing protection was explicitly requested
  by the operator, coordinate before changing it.

### What this looks like

- **Checkout:** Give a rebuildable `/workspace/project/target` its own
  `NONE` valuation, preferably before the first large build. Verify the
  exact sources and lockfile needed to build it. If the checkout holds valuable edits or commits with no verified
  copy, rate the checkout based on that loss. Give the cache its own
  lower rating so that keeping the work doesn't mean keeping every build.
- **Benchmark:** Give repeatable scratch a `NONE` valuation only after
  checking that the inputs, code, and necessary records remain available.
  If a rerun restores everything useful, count the runtime as recovery
  time. If it can't reproduce the original observation, keep the original
  result and the receipts that show how it was produced, not all scratch.
- **Shared build cache:** Before building or downloading a large second
  copy, look for a compatible shared cache. For example, Lean worktrees
  using the same toolchain and dependency revisions may be able to share
  compiled dependencies via the build tool's cache or symlinks. Don't
  share mutable build outputs across incompatible branches. Register the
  actual storage separately from its links and account for every consumer.

## Make and check a registration

For example, put this in `target-value.rs` after verifying that your
checkout's `target/debug/` contains only the outputs it describes:

```rust
fn main() {
    println!("{}", r#"{"permanent_loss":"NONE","recovery_seconds":900,"text":"Rebuildable Cargo debug outputs. Run cargo build --locked from /workspace/project using its existing source and Cargo.lock. A clean build took about 15 minutes."}"#);
}
```

```sh
rustc --target wasm32-wasip1 target-value.rs -o target-value.wasm
janise register --path /workspace/project/target/debug --valuation target-value.wasm
janise list
```

Check the exact path in `janise list`. Janise runs the valuation before
accepting it and stores its own copy of the module. If registration
fails, fix the reported problem and try again. If a previously working
valuation fails during cleanup, its data is treated as `UNKNOWN` until
you fix it and register it again; an absent applicable registration is
also `UNKNOWN`.

Rebuild the module and register the same path again when its rating or
recovery instructions change. You can register a path before creating
it if the valuation handles a missing path.

## If Janise moves your files

- A `JANISE_NOTISE.md` that says **moved to bin** gives the restore path.
  You can move the item back while it's there. Don't overwrite new work.
  Binning doesn't free disk space, and staged items can be purged in an
  emergency. Keep verified copies of important data outside the managed
  filesystem.

See the [operating guide](operating.md) for configuration, advanced
valuations, and the optional advisor interface. See the [design](design.md)
for implementation details.
