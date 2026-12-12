# Janise design

This is the initial implementation design. The Intent Records are the
source of user requirements. Concrete choices below resolve details for
a small initial implementation; they do not introduce independent product
requirements. No remote execution or container infrastructure belongs here.

## Configuration and registration

```json
{
  "wake_up_interval": "5 minutes",
  "space_limit_warning": "50GB",
  "space_limit_light": "20GB",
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
specifies the namespace, not the pressure budget. Require emergency <
light < warning. GB denotes decimal gigabytes. Intervals are a positive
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
records of automatic bins (see Deletion). The registration table is:

```sql
CREATE TABLE registration (
    path BLOB PRIMARY KEY NOT NULL,
    store BLOB NOT NULL,
    notification_script INTEGER NOT NULL,
    warning_script INTEGER NOT NULL,
    idle_since INTEGER,
    observed TEXT
)
```

`path` and `store` hold the exact bytes of their paths. The two script
columns say whether the registration has its own notification and
warning scripts. `idle_since` and `observed` hold the retention clock
of a registration whose path Janise deleted, and are null otherwise.
`observed` is how the path looked at the last wake-up: `missing`,
`notice` or `active`, or null before the first look.
SQLite is embedded through rusqlite with its bundled SQLite build. The
registry is not edited manually.

Commands: `janise init`, `janise run [--daemon] [--dry]`,
`janise register --path PATH --valuation MODULE` (with optional
`--notification-script` and `--warning-script`), `janise unregister --path PATH`,
and `janise list`. Registering the same path replaces its record and retention
clock. Nonexistent paths can be registered. `janise list` prints every
registration with its store, scripts, and, for a deleted path, the time it
became idle.

`janise register` runs the copied valuation on the path once, under the
configured limits, before recording anything, so it needs a valid
configuration. If that valuation fails in any way, the command fails
completely: nothing is recorded, the new store directory is removed and
any earlier registration of the path is left as it was. A nonexistent
path's valuation still runs; it receives the path like any other.

Paths are Linux byte strings and Janise keeps them exact. Where a path
must be text (the agent's JSON in both directions, `janise list`,
reasons and diagnostics), it is written in one
encoding: valid UTF-8 stays as it is, `%` becomes `%25`, and every byte
that is not part of valid UTF-8 becomes `%` followed by two uppercase
hexadecimal digits. Decoding reverses this exactly; any other `%` is
invalid. So `/data/caf\xE9` is written `/data/caf%E9`, and a name that
really contains `%E9` is written `%25E9`.

Registration copies the valuation module and any hook scripts into a
fresh store directory owned by that registration, as `valuation.wasm`,
`notify` and `warn`. Copies are never shared between registrations, even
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

When Janise deletes a registered path, the registration stays, with its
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
needed after deletion. Custom warning and notification hooks from the
effective registration apply to its candidates, receiving the actual
affected path, even when its valuation failed; exceeding the
instruction limit warns at the registered path itself. Do not fall back to an ancestor's hook when the effective
registration does not provide one: use the default.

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
as already cleared. A directory containing ordinary data again becomes
a normal candidate. Files and symlinks can be removed as entries; the
directory-specific warning and notice files apply only to directories.

## Deletion

Deleting an item takes two steps. First rename it into an owned bin
within the same mount under a fresh unique name. The rename removes the item from its path atomically,
whether it is a file, a symlink or a directory tree; at that moment the
item counts as deleted. Then remove the moved entry from the bin,
recursively for a directory, and measure available space afterwards.

If renaming an unchanged directory fails, try moving its eligible
children individually into the bin. The failure itself triggers this
fallback, not the directory's name, mount status, or error code. Keep
the original directory, skip protected paths and bins, and leave a
notice there when contents were moved. An unavailable bin or an entry
that cannot be moved is left alone: nothing is deleted in place. After
a successful rename the deletion stands even if removal from the bin
fails partway: notify as for any deletion and report the removal failure.

Bin placement is automatic and deterministic, not configurable. Prefer
a dedicated directory beneath the mount root (or the configured root
when it is inside that mount). Even if two mounts share a filesystem,
rename across them may fail; keep bins within the appropriate mount.
At startup and every real wake-up, try to initialize bins for mounts
with potentially reclaimable data, even without pressure. Skip mounts
whose governed data are entirely infinite, accounting for nested
registrations and changing valuations. If the preferred bin cannot be
created, try a sibling bin in the parent of the selected candidate at
deletion time. Reuse an appropriate owned bin when possible.

Keep a durable record in the existing SQLite registry for every bin.
Choose a nonexistent path and commit the record before creating it.
At each real wake-up, clean up previously recorded owned bins and
remove records only when the bin is confirmed absent, including an
interrupted creation that left no bin. Retain records for recoverable
cleanup failures. Never treat an unrelated directory, unavailable mount
or replacement mount as a Janise-owned bin. The ownership mechanism
must be simple; a record of a pending creation alone must not authorize
recursive removal of unrelated contents.

Recorded bins are never candidates, never explored during candidate
discovery, and never receive warnings or notices. Neither candidate
nor bin cleanup crosses mount boundaries. Recursive removal checks
kernel mount IDs, including bind mounts that share a device number. Dry runs do not create,
empty or remove bins and do not modify their records.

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
  valuable checkout: this is the registrant's side of a space
  negotiation (see Agent interface). Both estimates are required for
  finite valuations; the explanation is not parsed into a score and
  does not oblige Janise to measure sizes. Put all descriptive information
  about the path in `text`, including fixed context and facts discovered at
  runtime. Other fields are ignored.

An equivalent replacement is sufficient: bitwise determinism is not a
valuation criterion. A nondeterministic simulation may be replaceable
without loss, and a deterministic computation may be irrecoverable if
its inputs have disappeared. Reevaluate after each deletion, since
recovery routes and consequences can change.

Measure available space independently of estimates. Do not eagerly
measure candidate sizes or access times. These are optional tie-breakers,
not prerequisites for deletion or promises of reclaimed bytes. The script
need not report them. Discovery may still read metadata needed to identify
entries and respect filesystem and registration boundaries.

A valuation must complete within `valuation_instruction_limit` units of
fuel. Time spent waiting on the filesystem consumes no fuel, so load
does not count against a valuation's fuel. When the limit is exhausted,
stop the valuation; it has failed.

Whenever a stored valuation fails, for any reason, delete its stored
`valuation.wasm` and execute the affected item's warning hook (or
default warning notice) explaining the failure and its consequence. Do
not immediately delete the registered item solely because of this.
Keep the registration and its hooks; it has no valuation, so
its items are UNKNOWN permanent loss with null recovery seconds until the
path is registered again, whatever its ancestors' valuations. If deletion of the module fails,
report that outcome in the warning and still treat the valuation as
failed.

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

Exclude infinitely valued candidates first. Order the rest by their
effective valuation's ascending permanent loss (NONE, UNKNOWN, MINOR,
MAJOR, CRITICAL), ascending recovery seconds (null after finite values),
older access time, larger size, then path. An unregistered item takes
UNKNOWN with null recovery seconds, and so does an item whose
registration's valuation failed. Trap, nonzero exit, malformed output,
exhausted fuel, the memory and output limits and the wall-clock backstop
are all failures; each deletes the stored module and has the same
consequence.

NONE permanent loss with zero recovery seconds is the lowest possible
rank, and items with it are ordered by path alone. Efficiency takes
precedence over a single global path order among them: candidates are
ranked in path order, unregistered ones without running anything, and
the first one found with this rank is selected at once, without valuing
the rest. Do not inspect access times or calculate subtree sizes for
it.

For remaining items, consult access times only if the valuation alone
does not distinguish the best candidates, and calculate sizes only if
access times do not resolve that tie. No full-tree size scan or eager
atime inventory is required. A valid response expressing uncertainty
is distinct from a failed valuation. No weighted score, learning system,
or historical valuation database.

## Collection loop

The daemon wakes at the configured interval, recovers old bins and
processes registration retention. Discover reachable mounts, measure
available space independently per filesystem, and prepare eligible bins.
The following pressure policy applies independently to each filesystem.
At or above the warning limit, do not traverse it for collection decisions. At or
above the light limit but below the warning limit, predict the next
eligible deletion using deterministic ordering and, if it is a
directory, warn it; a predicted file gets no prospective warning. Do not delete candidates or invoke the agent in this
warning-only band. The instruction-limit policy still applies to stored
valuation modules. Below the light limit, repeat:

1. Discover current candidates and evaluate only as far as necessary
   to make the next decision. In deterministic mode, obtain fresh
   valuations in path order, stopping at the first candidate with NONE
   permanent loss and zero recovery seconds.
   When consulting the agent, supply fresh valuations for its candidates
   without eagerly measuring sizes or access times.
2. If there are no eligible candidates, stop collection on this filesystem
   for this wake-up.
3. Under light pressure, select the first candidate in deterministic
   order as the likely deletion if pressure persists; issue its warning
   if it is a directory. Skip prospective warnings in emergency mode.
4. If above the emergency limit and an agent is configured, consult it.
   Otherwise use deterministic order.
5. An explicit agent abstention ends this filesystem's collection for
   this wake-up, even if pressure reaches emergency while the agent runs.
   Other filesystems remain independent. The next wake-up measures again
   and bypasses the agent if pressure is then at emergency. There is no
   immediate recheck. A failed, timed-out or malformed agent response
   uses the deterministic choice. After any other agent response,
   measure free space once: at emergency pressure, disregard the agent's
   choice and use deterministic order.
6. Under light pressure, warn the selected directory if not already
   warned in this wake-up, then delete that one candidate (see
   Deletion) after checking the latest registry in its transaction. The
   decision stands even if pressure changes while that warning is
   delivered; there is no further measurement before deleting.
   Emergency mode does not wait for warnings.
7. Notify after successful deletion and measure available space again
   once the item has been removed from the bin. Log that measured count
   after every live deletion. Repeat only if more space is needed, unless
   the operator is running interactive critical mode. Do not estimate reclaimed bytes
   by scanning an inexpensive candidate before deleting it.

Emergency collection begins at or below the emergency limit and never
invokes the agent while in that mode. If free space rises above the
emergency limit, return to light-mode behavior. A failed deletion is
not retried during the same wake-up.

`janise run` performs one wake-up and exits. With `--daemon`, it repeats
at the configured interval and reloads the configuration every wake-up.
The loop maintains no persistent filesystem inventory or dependency graph.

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
`--daemon` is incompatible with interactive mode. An interactive run does not
recover old bins, expire registrations or delete failed stored valuations.
It prepares a bin only after an interactive approval.

## Dry run

`janise run --dry` previews one wake-up and exits. Adding `--daemon`
repeats the preview at the configured interval.
It changes nothing: it deletes nothing, creates, empties or removes no
bins and writes no warning files or notices. It runs no warning or
notification hooks. It consults the agent using the same mode and
overrides as a live run; the response is used only for the preview.
The configured agent must itself be safe to run without making changes
during a preview.
It keeps a failed valuation's stored module and leaves the
registry, including retention clocks, as it is (opening it read-only). It takes no daemon lock,
so it can run beside the daemon. It needs the same configuration and
registry as the daemon.

Instead of acting, it prints each action as a `janise: would ...` line,
at most once per dry run:

- predicted cleanup of recorded bins; automatic bin creation is not performed;
- `would remove the registration of PATH and its store` for a
  registration whose path stayed idle for the retention period;
- `would delete MODULE` and `would warn DIRECTORY` for a valuation that
  fails, with the reason its warning would carry;
- `would warn DIRECTORY: REASON` for forecasts and light-pressure
  warnings of selected directories;
- `would delete PATH (SIZE bytes) under light pressure` or `under
  emergency pressure`, with the available space and the limit it is
  measured against, followed by the effective valuation's description:
  its registration, permanent loss, recovery time and text.

It also prints each affected filesystem and the available space measured
on it. Valuations run as
usual; they are read-only. When the selected mode or explicit override
consults an agent, the forecast uses the agent’s eligible choice and
reports any warnings without delivering them.
The reported disk pressure is the actual measurement, including when
an explicit mode or agent flag changes the decision policy. Reported retention removals are excluded from
subsequent discovery, and a module whose failure was reported is treated
as absent for the rest of the dry run.

A dry run cannot measure the space a deletion frees, so it estimates it.
Each reported deletion measures the candidate's apparent size (as for
tie-breaking, a walk of its subtree), adds it to the measured available
space for that filesystem and excludes the candidate from later discovery.
The dry run stops collection on each filesystem when its estimate reaches
the light limit or no eligible candidate remains. Leftover bin entries
are not counted; recorded bin paths may still partition the simulated
candidate namespace. Since nothing is
deleted, later valuations see the filesystem as it is, so a real
wake-up may decide differently after its first deletion.

## Agent interface

The agent receives JSON on stdin with the current filesystem's pressure,
the measured mount (`pressure.available_on`), its eligible candidate paths
and their mounts (`mount`), effective valuations (including `text`), the
effective registration (null for an unregistered item, whose valuation
is UNKNOWN permanent loss with null recovery seconds), and the failure
of that registration's valuation (null when it succeeded). A failed
registration's items are UNKNOWN too; the agent may weigh their
ancestors itself. It
contains no sizes or access times, even ones Janise already measured
for its own ordering; the agent measures whatever it needs itself
within its time limit.
Paths in the input and the answer use the path encoding described under
Configuration and registration; an answer path decodes to a candidate's
exact path or is rejected like any other non-candidate.
It returns either `{"delete": "/path"}` or `{"abstain": true}` on stdout,
optionally with a list of space negotiation warnings:

```json
{
  "abstain": true,
  "warn": [
    {"path": "/workspace/skrynia", "reason": "target/ is 180 GB; register it separately as rebuildable or clean it."}
  ]
}
```

Janise accepts a single candidate from the current list, not arbitrary
commands. The deterministic ordering is advisory to the agent: it may select
any eligible finite-value candidate or abstain. It cannot select an
infinitely valued candidate or a path outside the candidate list.
The agent is optional and never required for progress.

Space negotiation is the agent's tool for an item that is too valuable
to delete as a whole but occupies more space than it should. Each `warn`
entry must name a current candidate. Janise delivers it like any
prospective warning (custom warning script of the effective
registration, otherwise a default warning file; for a file candidate, its
containing directory), with the agent's reason. The owner answers by
reducing the footprint, registering the large part separately with a
lower value, or explaining the space in its valuation's `text`. Negotiation warnings are
advisory: they neither delete nor protect anything, and they do not
replace the warning for the selected deletion. Invalid entries are
reported and skipped without invalidating the decision. Janise delivers
at most one negotiation warning per path in a wake-up and silently skips
later requests for the same path. This bounds the negotiation warnings
of one wake-up; it does not bound them across wake-ups, so an agent that
asks for the same path at every wake-up gets one warning delivered at
every wake-up (a default warning whose reason is unchanged is a
duplicate and writes nothing).

## Hook execution

Valuations are WebAssembly modules and run as described under Valuation.
Everything else is a hook: the configured agent and global notification
scripts, and each registration's stored warning and notification
copies. Execute each hook directly by its absolute path, using its
shebang where applicable, without interpolating arguments into a shell
command. Use the configured root as the working directory and inherit
the daemon environment. The agent receives its JSON on stdin and no
arguments; warning and notification arguments are specified below. For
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

## Warnings and notices

A warning is prospective and advisory, not a veto or mandatory grace
period. Prospective warnings go only to directory candidates: during
warning-only and light pressure warn the first predicted victim if it is
a directory, even if the agent abstains. Warnings about files (fuel
exhaustion and agent negotiation) still go to their containing
directory. Warn a selected directory before light-pressure
deletion, without a mandatory grace period. Emergency deletion proceeds
without a prospective warning. A failed valuation also triggers the
item's warning hook, with a reason explaining the failure (for fuel,
the instruction limit), the module removal outcome, and that the item
counts as UNKNOWN whatever its ancestors' valuations. Agent negotiation warnings
are described under Agent interface.

Run the custom warning script with the directory path and reason.
Otherwise write the reason, headed by the current UTC date and time
(`Date: 2026-12-11T05:17:58Z`), to
`$DIRECTORY/JANISE_WARNING-<16 hex digits>.md`, where the digits are the
64-bit FNV-1a hash of the reason. Distinct warnings accumulate across
wake-ups. A warning whose reason matches an existing file's is a
duplicate: Janise leaves that file, with its original date, and writes
nothing. The date is not part of the comparison. If writing a new
warning file fails, Janise removes the file it created, so a later
warning with the same reason is written in full; a failure to remove it
is reported with the write error. Janise does not
validate the target, or clean up or list earlier warnings. Warning files
are ordinary files: valuation and collection treat them like any other
content. Prospective
warnings state the warning and light limits, which stay the same between
wake-ups, so a repeated forecast for the same item is a duplicate.

After successfully deleting a directory, run its custom
notification script with the original path and reason. Otherwise
recreate the directory containing `JANISE_NOTISE.md` explaining why
it was deleted. These defaults apply to unregistered directories too.

If configured, the global notification script receives
`--urgency LOW|HIGH`, the path and the reason after a deletion.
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
- Warning-only mode does not remove candidates.
- Default warnings are dated and accumulate without duplicates.
- Agent failure cannot prevent emergency collection; the agent is not invoked there.
- Cheap decisions skip unnecessary discovery, valuations, atime and size measurements; a candidate with NONE loss and zero recovery is selected without valuing later candidates.
- Paths that are not valid UTF-8 survive the registry, listings and the agent exchange exactly and stay distinct.
- Failed deletions and hooks do not prevent progress on other candidates; timeout behavior follows the specified contract.
- A completed registration change is observed before the next deletion.
- A deleted path's registration stays until its path is idle for the retention period; activity at the path restarts the clock.
- A dry run leaves the root, the registry and the stores unchanged and reports what the wake-up would delete and warn, with independent space estimates.
- A pressured mounted filesystem can be collected while the root filesystem is healthy or read-only; shared-pool mounts count toward one budget.
- Infinite inheritance and overrides work across mount boundaries, and no collection or bin cleanup crosses a mount boundary.
- Automatic bin placement and sibling fallback work; healthy but potentially reclaimable mounts are prepared while fully protected mounts are skipped.
- Bin records precede creation and survive interrupted deletion; missing bins, recoverable failures, and unrelated directories are handled without data loss.

Deliberately out of scope for the alpha: general filesystem identity
revalidation beyond the required mount and bin ownership boundaries,
hardening store permissions, a reserved system-path allowlist,
measuring allocated instead of apparent size,
and a registration prefix trie.

This design is not authorization to run a janitor on a live filesystem.
Do not add speculative features, security policies, compatibility layers,
or unrequested improvements.
