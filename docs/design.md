# Janise design

This is the initial implementation design. The Intent Records are the
source of user requirements. Concrete choices below resolve details for
a small initial implementation; they do not introduce independent product
requirements. No remote execution or container infrastructure belongs here.

## Configuration and registration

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
  "agent_script": "/home/lubko/.local/share/janise/agent.sh",
  "notification_script": "/home/lubko/.local/share/janise/notify.sh"
}
```

The configuration is a JSON object and has no defaults: every key must
be present. A script that is not used is set to `null`. Thresholds refer
to available bytes on each reachable filesystem independently. The root
specifies the namespace, not the pressure budget. The emergency limit must
be below the light limit. GB denotes decimal gigabytes. Intervals are a positive
whole number of seconds, minutes or days, such as `300 seconds`,
`5 minutes` or `10 days`.
`valuation_instruction_limit` bounds each valuation's computational work,
measured as wasmi fuel: metered WebAssembly execution, roughly but not
exactly one unit per executed instruction. `valuation_memory_limit` bounds
each valuation's whole child process, module memory included, and
`output_limit` bounds the stdout Janise captures from a valuation or the
agent. `invocation_timeout` is the wall-clock limit for every hook, the
agent and the valuation backstop. `deleted_path_retention` is how long a
registration of a path Janise deleted stays once its path is idle (see
Retention). The initial values are starting points to be tuned.

The CLI and daemon share a SQLite registry containing registrations and
records of automatic bins (see Staging and deletion). The registration table is:

```sql
CREATE TABLE registration (
    path BLOB PRIMARY KEY NOT NULL,
    store BLOB NOT NULL,
    notification_script INTEGER NOT NULL,
    idle_since INTEGER,
    observed TEXT
)
```

`path` and `store` hold the exact bytes of their paths. `notification_script`
indicates whether the registration has its own hook. `idle_since` and
`observed` hold the retention clock
of a registration whose path Janise deleted, and are null otherwise.
`observed` is how the path looked at the last wake-up: `missing`,
`notice` or `active`, or null before the first look.
SQLite is embedded through rusqlite with its bundled SQLite build. The
registry is not edited manually.

Commands: `janise init`, `janise run [--daemon] [--dry]`,
`janise register --path PATH --valuation MODULE` (with optional
`--notification-script`), `janise unregister --path PATH`,
`janise whereis PATH`, `janise valuate PATH`, and `janise list`. Registering the same path replaces its record and retention
clock. Nonexistent paths can be registered. `janise list` prints every
registration with its store, scripts, and, for a deleted path, the time it
became idle.

`janise register` runs the copied valuation on the path once, under the
configured limits, before recording anything, so it needs a valid
configuration. If that valuation fails in any way, the command fails
completely: nothing is recorded, the new store directory is removed and
any earlier registration of the path is left as it was. A nonexistent
path's valuation still runs; it receives the path like any other.

`janise valuate PATH` (or `--path PATH`) is a read-only inspection. It
runs the most specific registered ancestor's stored module on the registered
path with the configured limits and the ordinary collection subpath guard.
Without a registration it reports UNKNOWN. `--module MODULE` instead runs
an operator-supplied WASM module on the requested path and reports its parsed
proposal, not collection eligibility. `--instructions` overrides the
positive instruction count and `--memory` overrides memory (positive bytes
or the configuration's decimal size units). Print JSON containing the
requested path, registration, module, evaluated path, loss, recovery time,
text, subpath, invalid-subpath flag and failure. A failed module reports UNKNOWN
and a nonzero status; inspection never removes it or runs hooks.
The daemon runs the same public `janise valuate` command with explicit
`--module` and `--raw` (unformatted module stdout). Its execution settings
can be supplied via `--root`, `--output`, `--target-free`, `--timeout-ms`,
`--instructions` and `--memory`. Complete execution settings need no
configuration file; otherwise missing settings use configuration defaults.
There is no separate worker command.

Paths are Linux byte strings and Janise keeps them exact. Where a path
must be text (the agent's JSON in both directions, `janise list`,
reasons and diagnostics), it is written in one
encoding: valid UTF-8 stays as it is, `%` becomes `%25`, and every byte
that is not part of valid UTF-8 becomes `%` followed by two uppercase
hexadecimal digits. Decoding reverses this exactly; any other `%` is
invalid. So `/data/caf\xE9` is written `/data/caf%E9`, and a name that
really contains `%E9` is written `%25E9`.

Registration copies the valuation module and any hook scripts into a
fresh store directory owned by that registration, as `valuation.wasm` and
`notify`. Copies are never shared between registrations, even
when their contents are identical. Replacing or unregistering a record
removes its store directory. Janise runs and deletes only these copies;
the operator's originals are never touched. To change a valuation or
hook, register the path again. A registration whose stored
`valuation.wasm` is missing has no valuation.

Use `$XDG_CONFIG_HOME/janise/config.json` (default `~/.config`) and
`$XDG_DATA_HOME/janise/registry.sqlite` (default `~/.local/share`), with
the store at `$XDG_DATA_HOME/janise/store/`. Reload configuration and
registry at each wake-up. A registry that cannot be opened or read
aborts collection and retention for that wake-up. `janise init`
explicitly creates the database with an empty registry if absent; it
must never replace an existing registry. Other commands do not
implicitly initialize it. Only one daemon may run for a given registry.

Every change to the registry, by the CLI or the daemon, runs in an
immediate SQLite transaction, which excludes other writers until it
commits; a writer waits for the one before it. Reload the registry
before each decision, and in the transaction that deletes, check that
it is unchanged; if it changed, discard the decision and restart
discovery. The transaction lasts through the move of the selected item
into the bin and the start of its retention clock, but not removing it
from the bin or running hooks. This lets a completed registration
affect the very next deletion.

## Retention

When Janise moves a registered path out of its live location, the
registration stays, with its
store, and its retention clock starts. At every wake-up, before
measuring space, Janise looks at the path of each registration whose
clock runs. The path is idle when it is missing or is a directory
holding only its deletion notice; anything else at the path is active.
Janise records what it saw and restarts the clock when the path is
active, when it becomes idle after being active, and when it changes
from one idle form to the other, such as the notice's directory being
removed. A
registration whose path stayed idle for `deleted_path_retention` is
removed with its store. Registering the path again replaces the
registration and stops its clock. Janise checks each such path with one
metadata lookup and at most two directory entries; it never scans
beneath it.

## Candidates and inherited valuation

Registrations may be nested, including at the configured root.
An item's effective registration is its nearest registered ancestor,
including the item itself, and its valuation is that registration's
valuation alone. A missing registration means exactly `permanent_loss`
UNKNOWN with a null `recovery_seconds`. A registration whose valuation
failed counts the same way: its items are UNKNOWN with a null
`recovery_seconds`, whatever their ancestors' valuations, including
infinity. Thus a nested registration can lower an inherited value, and
its failure removes any protection its ancestors gave. The agent sees
the failure and may weigh the ancestors more carefully.

For example, if / is registered as infinitely valuable, /workspace
as worthless, and /workspace/qai-repo as highly valuable:

| Item | Effective registration | Value |
| --- | --- | --- |
| /bin | / | Infinite |
| /workspace/foo.md | /workspace | Zero |
| /workspace/qai-repo/README.md | /workspace/qai-repo | High |

Partition the tree into maximal subtrees that do not contain a more
specific registration. A directory with a more specific registered
descendant is not itself a recursive deletion candidate; traverse
its children instead. Thus /workspace/foo.md can be deleted without
deleting /workspace/qai-repo. Even an infinitely valuable ancestor
does not prevent discovery of a lower-valued nested override.
For the initial implementation, do not combine multiple valuation
regions into a single recursive deletion. A registration is a policy
boundary, not necessarily a deletion unit.

Evaluate a registration once per decision iteration, passing its
registered path to the valuation; its result applies to all
candidates governed by that registration. An ancestor's valuation is
never needed for a candidate it does not govern. Reevaluate as
needed after deletion. A custom notification hook from the effective
registration receives the actual affected path after a move or deletion,
even when that registration's valuation failed. If there is no hook, use
the default rather than falling back to an ancestor's hook.

Discover mounts beneath the configured root, including the mount
containing the root. Consider each mount location first. An explicitly
registered mount root with no overlapping view supplies one candidate
for the contents it governs. Descend to independently registered regions
only where they exist. If a mount has no explicit registration, or if
mounted views overlap, partition its entries before selecting a region.
An approved whole mount uses the ordinary eligible-children batch. Distinguish mount identity (the rename boundary)
from filesystem identity (the shared available-space budget). Collect
only from the filesystem currently under pressure; consider eligible
paths across its mounts without counting aliases twice. Mountinfo root
paths identify overlapping regions of the same filesystem; ordinary hard
links remain distinct entries. Choose one deterministic representation
of an overlapping region when its registrations agree. If different
lexical registrations govern overlapping alias regions, leave that
region alone until the operator makes the registrations consistent. Never move entries across another mount’s boundary. Discovery partitions
ordinary candidates around boundaries. A whole-scope proposal still
honors those same partitions if the directory cannot be moved.
Symlinks remain entries, not directories to traverse. Nested registrations
bound selection across the entire namespace, including mount boundaries.
Do not descend into a homogeneous subtree just to discover candidates:
the subtree is already a candidate. Infinite-value subtrees without
nested overrides need no further exploration. Unavailable or read-only
mounts do not prevent collection on other mounts.

The walk emits a mounted root at most once and never also emits its own
governed entries as candidates. Interior candidates are in disjoint
regions belonging to separate registrations, or in a partition of an
unanchored or aliased mount. A valuation can leave a candidate unchanged
or narrow it within its region, but cannot move up. Therefore two
distinct regions cannot nominate the same deletion path. In particular,
there is only one candidate that can nominate its mount location.

No special priority is assigned based on names such as bin or home.
Janise is subject to the same registration rules as other applications.
The operator registers the files needed for Janise to keep operating,
or places them outside the managed filesystem. No implicit system-path
allowlist or exemption is introduced. Deleting files that Janise, its
hooks or the inputs of valuations depend on is an accepted risk.

A directory containing only its own Janise deletion notice is treated
as already cleared. A directory containing ordinary data again becomes a normal candidate
on a subsequent wake-up, provided no earlier generation remains in a bin.
Each collection sweep attempts a concrete target at most once, even if
it is immediately recreated. Exclude overlapping paths and aliases after
resolving valuation subpaths, rather than excluding entire registrations.
A retained-directory batch is attempted only once as a batch, but only the
actual moved paths exclude overlapping regions. Untouched independent
registrations remain eligible. Mount-root batches check exclusions on
individual children. Dry runs simulate the same distinction. Files and symlinks can be removed as entries. The
default notice applies only to directories.

## Staging and deletion

Rename the selected item to an owned bin on its mount. Each item has its
own directory containing the moved payload and a durable receipt with
its original path, governing registration and effective valuation. Write
the receipt before renaming the item. The receipt rates that version of
the item; do not rerun the valuation against its old path, which might now
hold something else. With no valuation or a failed one, retain UNKNOWN.
Infinite items do not enter the bin.

If the directory itself cannot be renamed, move its eligible children
individually and keep the original directory. Each moved child has an
exact restore path. Do not include other registrations, protected children,
bins or mounts. If no bin is available or a path cannot be moved, leave it
alone. Never delete a selected path in place.

Prefer a bin beneath the mount root (or configured root if inside the
mount). Reuse verified bin directories across wake-ups, or create one
beside a candidate if mount-root placement is unavailable. Even mounts on
the same filesystem have separate rename boundaries. Record a new bin path
in SQLite before creating it, verify its identity before reuse, and forget
a record only when the directory is confirmed absent. Unrecognized entries
are not adopted or removed. Discovery never visits bins as live candidates.
Purge and size accounting do not cross mount boundaries.

## Deletion history

Keep one row per moved generation in the local SQLite registry, keyed by its
exact bin payload path. Record the original path and staging timestamp in the
move transaction, and the completion time after a confirmed permanent purge.
Receipts recover staged moves that were interrupted before their transaction
committed. A missing payload without a recorded successful purge is not proof
of deletion: report it as missing/restored/unconfirmed. Unavailable or
unverified bins are not reported as recoverable. Recovery inspects bin entry
metadata and receipts, not entire payload trees.

`janise whereis PATH` is read-only; it lists every retained matching generation,
including a staged ancestor and the requested relative path within its bin.
Report present live data separately. Keep currently held history indefinitely;
rotate completed or confirmed-missing rows after seven days. Dry runs do not
write history. SQLite and filesystem operations cannot commit atomically;
an interrupted purge whose completion was not recorded remains unconfirmed.

## Valuation

A valuation is a WebAssembly module targeting WASI preview 1, so that
its work can be metered on any host without hardware performance
counters. Janise runs the stored copy in an embedded interpreter with
fuel metering, wasmi,
with the registered path as its first argument after the program name
and a JSON pressure snapshot as its second argument. The snapshot has
`available_bytes` (available on the filesystem containing the path, or
`null` if unavailable) and `target_free_bytes` (the configured light
threshold). It informs the valuation without granting control of the
threshold. The configured root is preopened read-only at the same
absolute path; the environment is empty and stdin is closed.

Read-only, root-confined access is Janise's responsibility. Directory
descriptors are kernel directory descriptors, and every path a valuation
names is opened beneath one with openat2(2) and `RESOLVE_BENEATH`, so the
kernel refuses absolute paths, `..` and symlinks (intermediate or final)
that would leave that directory. Relative symlinks that stay beneath it
work as usual; absolute symlinks are refused. Only reading operations
pass through: listing, reading links, file status, and opening files and
directories for reading. Creating, removing, renaming and linking
entries, changing timestamps, and opening for writing, creation,
truncation or appending fail. `fd_fdstat_get` advertises only the rights
the host supports. This requires Linux 5.6 or later; collection additionally requires Linux 5.8 or later for statx mount IDs.

Read one JSON object from stdout:

```json
{
  "recovery_seconds": 3600,
  "permanent_loss": "NONE",
  "text": "The source is committed; rebuilding restores equivalent functionality. target/ holds Rust build outputs for three toolchains; they rebuild in about 20 minutes."
}
```

A finite result can add `"subpath":"cache/obsolete"` to propose one
descendant relative to the path Janise passed to the module. Omit
`subpath` or use `"."` to propose the whole item, subject to the usual
boundaries. An explicit relative proposal narrows the eligible discovery
region; it never makes a larger region eligible.
Only ordinary path segments are allowed, using the path encoding below
for non-UTF-8 bytes and literal percent signs. An absolute path, an
empty segment, a dot or parent segment inside a path, a symlink ancestor,
or a proposal crossing a mount, another registration, or a bin is
invalid. The ordinary parent region then ranks as UNKNOWN.
A proposed entry that is no longer present or was already cleared is
not selected. A live pass reevaluates after a successful deletion; a
dry preview does not remove entries and will not repeat a proposal.

The valuation answers a counterfactual: if this proposed item were deleted now,
given everything else currently available, what would it cost to restore
its useful information or functionality, and what useful value would
remain lost even after practical recovery?

- `recovery_seconds`: nonnegative estimate of elapsed seconds to restore
  the useful state, conditional on restoration being needed. Include
  fetching, rebuilding and necessary manual work. Zero means there is
  nothing useful to restore or restoration is effectively immediate.
  JSON null means no meaningful recovery time can be estimated, including
  when no recovery route is known. It does not mean zero.
- `permanent_loss`: expected residual harm after practical recovery.
  NONE means no useful information or functionality is lost permanently;
  MINOR means limited lasting harm; MAJOR means significant useful work
  or functionality is lost; CRITICAL means severe lasting consequences;
  UNKNOWN means the consequences cannot be reasonably assessed.
  These are ordered categories, not numerical damage units or deletion
  vetoes. UNKNOWN is above NONE and below MINOR, MAJOR and CRITICAL. Loss of irrelevant bytes is not permanent loss in this sense.
- To express infinite value, return the JSON object `{"permanent_loss":
  "INFINITE"}` with optional `text` and no recovery estimate. This
  explicitly excludes the governed candidates from deletion in both
  modes, including agent selection. A nested registration can override
  this value. A failed valuation is never infinite and never inherits
  infinity from an ancestor: its items are UNKNOWN.
- `text`: optional but encouraged explanation of the recovery route,
  dependencies, uncertainty, upcoming uses, and consequences. Valuations
  are also encouraged to explain here what occupies the item's space and
  why it is kept, for example large rebuildable build outputs inside a
  valuable checkout. The agent can use this context when it recommends
  a candidate. Both estimates are required for
  finite valuations; the explanation is not parsed into a score and
  does not oblige Janise to measure sizes. Put all descriptive information
  about the path in `text`, including fixed context and facts discovered at
  runtime. Other fields are ignored.

An equivalent replacement is sufficient: bitwise determinism is not a
valuation criterion. A nondeterministic simulation may be replaceable
without loss, and a deterministic computation may be irrecoverable if
its inputs have disappeared. Reevaluate after each deletion, since
recovery routes and consequences can change.

Measure available space independently of estimates. Select within the
lowest permanent-loss tier, preferring known recovery estimates within
that tier. Estimate reclaimable allocated bytes, excluding multiply linked
files and crossing no mount boundary. Rank useful candidates by bytes
divided by recovery seconds plus one second of decision cost; repeated
recent moves multiply that cost (at most eightfold). Recent means the last
twelve configured wake-up intervals, and includes overlapping original paths.
A candidate with zero recovery, no recent move, and enough estimated bytes
to cover the whole deficit is sufficient without further valuations.

Otherwise sample up to eight positions spread across the recovery/history
ordering of the lowest tier. Measure at most 2,048 entries per candidate
and stop measuring when its estimated bytes cover the deficit. If none
can contribute at least one eighth of the deficit, double the sample until
all have been considered, then expand unfinished scans to 65,536 entries.
Prefer useful candidates by the efficiency estimate; if none is useful,
choose the best available estimate. Break ties by older access time and
path. These estimates are scheduling hints, not guarantees of freed blocks.

A valuation must complete within `valuation_instruction_limit` units of
fuel. Time spent waiting on the filesystem consumes no fuel, so load
does not count against a valuation's fuel. When the limit is exhausted,
stop the valuation; it has failed.

Whenever a stored valuation fails during collection, delete its stored
`valuation.wasm` and log the failure, its consequence, and the outcome of
removing the module. Do not delete the registered item solely because of
this. Keep the registration and its notification hook. Its items are
UNKNOWN permanent loss with null recovery seconds until the path is
registered again, whatever its ancestors' valuations. Treat the
valuation as failed even if Janise cannot remove the module.

A valuation blocked in a host call consumes no fuel. The
`invocation_timeout` wall-clock backstop stops it. Each valuation runs in
a child `janise` process, so the backstop can terminate it even inside a
blocking host call. The child limits its own address space to
`valuation_memory_limit` with `RLIMIT_AS`, so module memory, host buffers
and module compilation are all bounded; host reads never allocate more
than the module's memory. Printing more than `output_limit` bytes traps
the module, and the parent never captures more than that. Exceeding the
memory or output limit, or the backstop, is a failure like any other: it
deletes the stored module, even when the backstop fired only because
the machine was slow.

Exclude infinitely valued candidates. Rank the remaining candidates by the
reclamation policy above. An unregistered item or failed valuation is
UNKNOWN with unknown recovery time. A valid response expressing uncertainty
is distinct from a failed valuation. No numeric weight trades permanent-loss
categories against bytes reclaimed.

## Collection loop

Between ordinary live automatic daemon wake-ups, poll actual availability
at most five seconds apart. A newly crossed emergency threshold wakes the
daemon early. An already-critical pool does not repeatedly trigger immediate
wake-ups when collection is blocked. Thresholds and normal intervals are
unchanged; forced, interactive and dry modes retain their ordinary interval.

On every wake-up, recover bin placements, process registration retention,
and discover reachable mounts. Each filesystem's pressure budget is
independent, including when it is visible through multiple mounts.

Janise distinguishes **real available bytes** from **effective available
bytes**. Real availability is the same filesystem measurement as
`df` uses. Effective availability is real availability plus the
allocated payload bytes in verified, not-known-blocked bins on that filesystem. Sparse holes
and multiply linked files are not credited; this is an estimate, not a
guarantee of reclaimed bytes. A rename into the bin itself frees no space.
Measure existing bin payloads only on filesystems where a pressure decision
can require it. During the wake-up, credit new stages and remove the credit
of entries that are purged. Persist failed purge status in deletion history;
report blocked bytes separately and do not count them toward effective free
space. Retry those entries on subsequent emergency wake-ups. A dry run
cannot claim free space from a known blocked entry.

- At or below the real emergency limit, first purge an eligible existing bin
  entry. Choose the lowest retained valuation among the bin entries, so a
  binned MAJOR is purged before any unbinned NONE. Recheck actual availability
  after every purge. If no eligible bin entry remains and measured pressure
  is still at emergency, select an ordinary path, move it into the bin and
  purge it. In unattended collection, a failed bin purge must not permit
  unbinned deletion while that pool still has verified staged entries.
  During permanent bin removal, make sealed directories writable when
  permissions permit; never change permissions merely to stage an item.
- Above the real emergency limit, use effective availability. At or above
  the light limit, skip collection. Below the light limit, discover and
  value candidates, optionally request an agent recommendation, and move
  the selected item to the bin.
  It can be restored while it remains there. Stop staging once effective
  availability reaches the light limit. A failed or ineligible agent
  response falls back to the deterministic candidate.
- Remeasure before acting. If an agent call started under light pressure
  and real space crosses into emergency, discard that choice and start
  again with the bin-first rule. A failed move or purge is not retried in
  the same wake-up. Log measured available bytes after each purge and both
  real and effective bytes after a reversible move.

Explicit light mode stages items without purging, even under emergency
pressure. Explicit critical mode disables the default agent;
interactive critical may approve permanent deletions regardless of the
thresholds. Other automated moves and purges honor their pressure limits.

`janise run` performs one wake-up and exits. With `--daemon`, it repeats
and reloads its configuration at each wake-up.

## Interactive collection

`--interactive` pauses after selecting a candidate and before moving anything
into a bin. The operator can approve the proposed path, skip its governing
registration for the remainder of this run, approve the whole parent
registration path instead of a subpath, or stop. With no governing
registration, only the path can be skipped. Other registrations, including
nested ones, retain independent eligibility.

The whole-parent choice uses ordinary whole-region deletion boundaries. It
is not offered if enlarging the target would remove another registration,
cross a mount or include a bin. For a registered mount root, use the existing
eligible-children batch. The subpath valuation does not describe the larger
target. A registry, target or mount change invalidating a pending decision
requires a new decision; no approval is transferred to a new target.

Explicit critical mode with `--interactive` does not stop at the configured
free-space limits; it continues to offer eligible candidates. The pressure
limits still apply to unattended collection. End of input stops the run.
Skipping is not a deletion and does not consume
`--one`. `--dry` simulates the approved choices without changes.
`--daemon` is incompatible with interactive mode. An interactive run requests approval before purging an existing bin entry.
It does not expire registrations or delete failed stored valuations, and
prepares a new bin only after an approval.

## Dry run

`janise run --dry` simulates one wake-up without changing files, bins or
their records. `--daemon` can repeat the preview. It emits no notices
and uses the same configured agent policy as a live run. The
agent script itself must be suitable for preview use.

A preview distinguishes `would move ... to bin`, `would purge` an
existing bin entry, and `would delete` a target selected under emergency
pressure. Estimated stage credit increases effective availability only;
estimated deletion adds to simulated measured free space. Later valuations
still see the original filesystem. Reported retention removals and failed
stored modules are excluded from subsequent decisions without mutating
the registry or files.

## Agent interface

The agent receives JSON on stdin with current filesystem pressure, eligible
candidate paths, mounts, registrations, valuations and failures. Each candidate
also includes `estimated_bytes` (null if not measured; a bounded estimate capped
at the deficit) and `recent_moves`. Paths use the existing lossless encoding.

It must return an ordered array of one to sixteen eligible paths, optionally
with a reason:

```json
{
  "delete": ["/workspace/cache", "/workspace/old-build"],
  "reason": "These artifacts can be rebuilt."
}
```

Janise accepts only eligible current candidates, not arbitrary commands.
The deterministic ordering is advisory to the agent. The agent cannot veto
collection or authorize an infinitely valued or otherwise ineligible path.
Execute one action at a time. Retain the remaining recommendations as
ephemeral scheduling hints for this pool and sweep, re-discover and re-evaluate
the next target, require its registration and valuation to match, and measure
pressure again before acting. Discard a changed plan and reconsider.
Deterministic selection likewise retains only measured, useful known-NONE
candidates; a fresh valuation and meaningful size estimate are required
before reuse. Never use a cached ranking to escalate permanent loss.
An unavailable or invalid advisor response uses deterministic selection for
the remainder of this pool's sweep, avoiding repeated timeouts. The ordinary
emergency policy does not invoke the advisor.

## Hook execution

Valuations are WebAssembly modules and run as described under Valuation.
Everything else is a hook: the configured agent and global notification
scripts, and each registration's stored notification copy. Execute each hook directly by its absolute path, using its
shebang where applicable, without interpolating arguments into a shell
command. Use the configured root as the working directory and inherit
the daemon environment. The agent receives its JSON on stdin and no
arguments; notification arguments are specified below. For
other hooks, stdin is closed. Drain stdout and stderr while the process
runs. Read valuation and agent JSON from stdout; send diagnostics and
other output to ordinary stdout/stderr. Do not introduce a logging
database.

Hooks and the agent have the `invocation_timeout` wall-clock limit, the
same as the valuation backstop. The agent's captured stdout is bounded by
`output_limit`; more is an agent failure. Start each invocation, including each valuation's child
process, in a separate process group; on timeout terminate it and its
subprocesses, reap the child, and apply the specified failure behavior.
Treat unavailable hooks, nonzero exits and invalid required JSON as
failures. The service supervisor is responsible for log persistence.

## Notices

After moving or deleting a directory, run its custom notification script
with the original path and reason. Otherwise leave `JANISE_NOTISE.md` there.
For a staged directory the reason gives the exact bin location and
explains how to move it back without overwriting anything. Inflating a
valuation can delay reversible staging until emergency, when
Janise may permanently delete the item. These defaults
apply to unregistered directories too.

If configured, the global notification script receives
`--urgency LOW|HIGH`, the path and the reason after a move or deletion.
Judge by the effective valuation, which is UNKNOWN for a failed
valuation. Use LOW when permanent loss is NONE and recovery is
estimated to take at most 3600 seconds (one hour); use HIGH for longer
or unknown recovery cost or positive or unknown permanent loss
(including unregistered items, which are UNKNOWN). Low valuation priority
does not establish that an item is safe to delete. Hook failures do
not undo successful deletions or interrupt collection; report them as
failures.

## Development boundary

Test destructive behavior only on isolated temporary filesystem fixtures.
Acceptance tests must establish that:

- Nested inheritance works at arbitrary depth, including overrides of infinity.
- A failed valuation makes its items UNKNOWN, even under an infinite ancestor, and the agent sees the failure.
- Every valuation failure, including exhausted fuel, the memory and output limits and the backstop, deletes only that registration's stored module.
- An unregistered item ranks as UNKNOWN permanent loss: above NONE and below MINOR, MAJOR and CRITICAL.
- Registration runs the valuation; when it fails, nothing is recorded and an earlier registration stays.
- Registered scripts run from private store copies; originals are never run or deleted.
- A valuation, including one compiled from ordinary source, reads beneath the root but cannot modify the filesystem or reach outside the root, including through symlinks.
- Infinitely valued candidates cannot be deleted in either mode.
- Collection stops when the applicable threshold is satisfied.
- Agent failure cannot prevent emergency collection; the agent is not invoked there.
- Cheap decisions skip unnecessary discovery, valuations, atime and size measurements; a candidate with NONE loss, zero recovery, no recent move and enough estimated allocated bytes is selected without valuing later candidates.
- Paths that are not valid UTF-8 survive the registry, listings and the agent exchange exactly and stay distinct.
- Failed deletions and hooks do not prevent progress on other candidates; timeout behavior follows the specified contract.
- A completed registration change is observed before the next deletion.
- A deleted path's registration stays until its path is idle for the retention period; activity at the path restarts the clock.
- A dry run leaves the root, the registry and the stores unchanged and reports what the wake-up would stage or purge, with independent space estimates.
- A pressured mounted filesystem can be collected while the root filesystem is healthy or read-only; shared-pool mounts count toward one budget.
- Infinite inheritance and overrides work across mount boundaries, and no collection or bin cleanup crosses a mount boundary.
- Automatic bin placement and sibling fallback work; healthy but potentially reclaimable mounts are prepared while fully protected mounts are skipped.
- Bin records precede creation and survive interrupted deletion; missing bins, recoverable failures, and unrelated directories are handled without data loss.

Deliberately out of scope for the alpha: general filesystem identity
revalidation beyond the required mount and bin ownership boundaries,
hardening store permissions, a reserved system-path allowlist,
and a registration prefix trie.

This design is not authorization to run a janitor on a live filesystem.
Do not add speculative features, security policies, compatibility layers,
or unrequested improvements.
