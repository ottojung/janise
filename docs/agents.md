# Janise guide for agents

Keep the shared disk useful. Give Janise large, cheap things to reclaim
before it has to consider anyone's valuable work. Register paths you own
or have been asked to maintain; leave shared policy and other people's
registrations to the operator.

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
4. **Write down the recovery plan.** In the valuation's `text`, say what
   is here, what makes it large, what would be lost, and how to recover it.
   Include useful prerequisites and constraints, not secrets.

### Rate the loss, not the size or build time

| Value | Use it for |
| --- | --- |
| `NONE` | All useful state can be restored, or nothing needs restoring. Examples: compiler artifacts, dependency downloads, repeatable test scratch. |
| `UNKNOWN` | You couldn't establish what would be lost. Janise may still take it. Don't replace a known rating with `UNKNOWN` just because you haven't checked it. |
| `MINOR` | Small, tolerable permanent loss, such as incidental local notes that aren't needed to reproduce any result. |
| `MAJOR` | Significant lasting loss, such as unique benchmark evidence that a rerun wouldn't reproduce or substantial unpublished work. |
| `CRITICAL` | Severe permanent loss, such as the only copy of important local work. It is still eligible for cleanup. |
| `INFINITE` | The operator requires this data to survive every cleanup, for example a recovery credential with no alternative. Protect the narrowest path that meets that requirement. |

Use `recovery_seconds` for the time it would take to fetch, rebuild and
restore usable state. A two-hour build with intact inputs is still `NONE`
with `7200` seconds. Use `0` when nothing needs restoring and `null` if you
cannot estimate. Include the time to rerun interrupted work in the estimate. A disposable
build in use may cost a rerun; a service's only working binary or state
may prevent recovery. Check whether a service actually uses a path before
rating it as an ordinary cache.

Don't inflate valuations to keep your paths off the list. That deprives
Janise of cheap choices and can postpone a recoverable move until a disk
emergency, when an eligible path may be deleted permanently.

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

## When Janise warns or moves something

Read `JANISE_WARNING-*.md` and `JANISE_NOTISE.md`. If the warning asks
why a path is large, shrink it, split off the replaceable part, or explain
why the space is necessary in the valuation's `text`. Remove your own
finished scratch when it's no longer needed.

If the notice says the item was moved to the bin, it gives the actual
location and how to move it back while it's still there. Don't overwrite
new work at the old path. Moving an item to the bin doesn't free disk
space. Staged items can be permanently purged in an emergency, so keep
a verified copy of important data outside the managed space.

See the [operating guide](operating.md) for configuration, advanced
valuations, and the optional advisor interface. See the [design](design.md)
for implementation details.
