# Janise design

This is the initial implementation design. The Intent Records are the
source of user requirements. Concrete choices below resolve details for
a small initial implementation; they do not introduce independent product
requirements. No remote execution or container infrastructure belongs here.

## Configuration and registration

```toml
wake_up_interval = "300 seconds"
space_limit_light = "10GB"
space_limit_emergency = "2GB"
root = "/"
agent_script = "/home/lubko/.local/share/janise/agent.sh"
notification_script = "/home/lubko/.local/share/janise/notify.sh"
```

Both scripts are optional. Thresholds refer to available bytes on the
filesystem containing root. The emergency threshold must be below the
light threshold. GB denotes decimal gigabytes.

The CLI owns the TOML registry. Example format (illustrative paths only):

```toml
[[item]]
path = "/workspace/qai-repo"
valuation_script = "/home/lubko/.local/share/janise/valuations/the-qai.sh"

[[item]]
path = "/workspace/ivanka"
valuation_script = "/home/lubko/.local/share/janise/valuations/ivank.sh"
notification_script = "/home/lubko/.local/share/janise/valuations/ivank-notify.sh"
warning_script = "/home/lubko/.local/share/janise/valuations/ivank-notify.sh"

[[item]]
path = "/home"
valuation_script = "/home/lubko/.local/share/janise/valuations/ivank.sh"
metadata = "/home"
```

Commands: `janise run`, `janise register --path PATH --script SCRIPT`
(with optional `--notification-script`, `--warning-script`, `--metadata`),
`janise unregister --path PATH`, and `janise list`. Metadata is an opaque
string. Registering the same path replaces its record. Registration
persists after deletion. The registry is not edited manually.

## Candidates

Walk the configured filesystem. A registered directory is one unit of
valuation. An unregistered subtree without a registered descendant is
one candidate. An ancestor of a registered path must not be treated as
an unregistered candidate containing that path. For the first version,
nested registrations are rejected rather than introducing overlapping
valuation units. The configured root is the traversal boundary, not a
candidate. Stay on the measured filesystem; symlinks are entries, not
directories to traverse.

Unregistered items and items without a successful valuation have the
same lowest value, including system paths. No
special priority is assigned based on names such as bin or home.
Registration is a valuation, not a guarantee of preservation.
Janise runs with the operator's chosen permissions. Its configuration
and registry must remain available for the loop to function; the
operator is responsible for arranging that. Do not introduce an implicit
system-path allowlist or exemption.

A directory containing only its own Janise deletion notice is treated
as already cleared. A directory containing ordinary data again becomes
a normal candidate. Files and symlinks can be removed as entries; the
directory-specific warning and notice files apply only to directories.

## Valuation

Run a registered valuation script with the item path as its argument.
Read one JSON object from stdout:

```json
{
  "recovery_seconds": 3600,
  "permanent_loss": "NONE",
  "text": "The source is committed; rebuilding restores equivalent functionality."
}
```

The valuation answers a counterfactual: if this item were deleted now,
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
  vetoes. Loss of irrelevant bytes is not permanent loss in this sense.
- `text`: optional but encouraged explanation of the recovery route,
  dependencies, uncertainty, upcoming uses, and consequences. Both
  estimates are required; the explanation is not parsed into a score.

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

A valuation must complete within one second of wall-clock time. On
timeout, terminate the invocation, delete the valuation script file
itself, and execute the affected item's warning hook (or default
warning notice) explaining the timeout and its consequence. Do not
immediately delete the registered item solely because of a timeout.
Keep the registration and its other hooks; the missing script now
counts as a failed valuation. If deletion of the script fails, report
that outcome in the warning and still use the default low value.
Ordinary failures do not delete the script.

The initial deterministic order is lexicographic: items without a
successful valuation first, then successfully valued items by ascending
permanent loss (NONE, MINOR, MAJOR, CRITICAL, UNKNOWN), ascending
recovery seconds (null after finite values), older access time, larger
size, then path. Missing registration, missing script, nonzero exit,
malformed output and timeout all receive exactly the same lowest
default valuation. Within the lowest-value group, select by path alone. The same shortcut
applies to successfully valued items with NONE permanent loss and zero
recovery seconds, after the default-lowest group is exhausted. Do not
inspect access times or calculate subtree sizes for these items.

For remaining items, consult access times only if the valuation alone
does not distinguish the best candidates, and calculate sizes only if
access times do not resolve that tie. No full-tree size scan or eager
atime inventory is required. A valid response expressing uncertainty
is distinct from a failed valuation. No weighted score, learning system,
or historical valuation database.

## Collection loop

The daemon wakes at the configured interval. Measure available space.
At or above the light limit, do nothing. Below it, repeat:

1. Discover current candidates and evaluate only as far as necessary
   to make the next decision. In deterministic mode, an eligible
   unregistered candidate suffices without running unrelated valuation
   scripts. If no such candidate exists, obtain fresh valuations as needed.
   When consulting the agent, supply fresh valuations for its candidates
   without eagerly measuring sizes or access times.
2. If there are no candidates, stop this wake-up.
3. Select the first candidate in deterministic order as the likely
   deletion if pressure persists; issue its warning if it is a directory.
4. If above the emergency limit and an agent is configured, consult it.
   Otherwise use deterministic order.
5. An explicit agent abstention ends light collection for this wake-up.
   A failed, timed-out or malformed agent response uses the deterministic
   choice. Recheck free space before acting: at emergency pressure,
   disregard agent abstention and use deterministic order.
6. Warn the selected directory if it has not been warned in this round.
   Recheck free space, then delete that one candidate if still needed.
7. Notify after successful deletion and measure available space again.
   Repeat only if more space is needed. Do not estimate reclaimed bytes
   by scanning an inexpensive candidate before deleting it.

Emergency collection begins at or below the emergency limit and never
invokes the agent while in that mode. If free space rises above the
emergency limit, return to light-mode behavior. A failed deletion is
not retried during the same wake-up.

The loop has no periodic work other than the configured wake-up, and
does not maintain a persistent inventory or dependency graph.

## Agent interface

The agent receives JSON on stdin with pressure, candidate paths,
valuations (including text) and valuation failures. Sizes and access
times are included only if already needed and measured; omit unknown
measurements. Do not run a size scan or read access times solely to
populate this input.
It returns either `{"delete": "/path"}` or `{"abstain": true}` on stdout.
Janise accepts a single candidate from the current list, not arbitrary
commands. When candidates without a successful valuation exist, the agent may
choose among those or abstain; it cannot promote a successfully valued
item ahead of them. The agent is optional and never required for progress.

A bounded invocation (initially 30 seconds) prevents a stuck agent from
blocking the daemon. Valuation scripts have the separate one-second
limit specified above. Other hooks use the same bounded runner with the
30-second limit. Treat unavailable hooks or invalid output as failures.

## Warnings and notices

A warning is prospective and advisory, not a veto or mandatory grace
period. During light pressure warn the first predicted victim even if
the agent abstains. Warn a selected directory before deleting it when
possible. Emergency deletion does not depend on successful warning. A valuation
timeout also triggers the item's warning hook, with a reason explaining
the one-second limit, script removal outcome and low default valuation.

Run the custom warning script with the directory path and reason.
Otherwise write `$DIRECTORY/JANISE_WARNING.md` with the reason.
Update the file when the reason changes; an unchanged warning need
not be rewritten. No separate warning history is required.

After successful recursive deletion of a directory, run its custom
notification script with the original path and reason. Otherwise
recreate the directory containing `JANISE_NOTISE.md` explaining why
it was deleted. These defaults apply to unregistered directories too.

If configured, the global notification script receives
`--urgency LOW|HIGH`, the path and the reason after a deletion.
Use LOW when permanent loss is NONE and recovery seconds are known;
use HIGH for positive or unknown permanent loss or unknown recovery cost
(including unregistered paths and failed valuations). Low valuation priority
does not establish that an item is safe to delete. Hook failures do
not undo successful deletions; report them as failures.

## Development boundary

Test against isolated temporary trees. This design is not authorization
to run a janitor on a live filesystem. Do not add speculative features,
security policies, compatibility layers, or unrequested improvements.
