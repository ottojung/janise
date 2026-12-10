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

Unregistered items have lowest value, including system paths. No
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
  "time_cost_of_rerunning": 3600,
  "expected_damage_if_deleted": 5,
  "determinism_level": "MEDIUM",
  "text": "The original input is available elsewhere."
}
```

Time is in seconds, damage is a nonnegative number on an operator-chosen
common scale, and determinism is LOW, MEDIUM or HIGH. Text is optional.
A failed or malformed valuation is unknown, not a fabricated zero.

Measure available space independently of estimates. Candidate size and
filesystem access time are advisory observations, not promises of
reclaimed bytes or complete usage history.

The initial deterministic order is lexicographic: unregistered items
first; then valid registered valuations ordered by lower damage, higher
determinism, lower reconstruction time, older access time and larger
size; then unknown registered valuations. Break remaining ties by path.
For unregistered items, use older access time, larger size, then path.
No weighted score, learning system, or historical valuation database.

## Collection loop

The daemon wakes at the configured interval. Measure available space.
At or above the light limit, do nothing. Below it, repeat:

1. Enumerate current candidates and obtain fresh valuations.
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
   Repeat until the light limit is reached or no candidates can be deleted.

Emergency collection begins at or below the emergency limit and never
invokes the agent while in that mode. If free space rises above the
emergency limit, return to light-mode behavior. A failed deletion is
not retried during the same wake-up.

The loop has no periodic work other than the configured wake-up, and
does not maintain a persistent inventory or dependency graph.

## Agent interface

The agent receives JSON on stdin with pressure, candidate paths, measured
sizes and access times, valuations (including text) and valuation failures.
It returns either `{"delete": "/path"}` or `{"abstain": true}` on stdout.
Janise accepts a single candidate from the current list, not arbitrary
commands. When unregistered candidates exist, the agent may choose
among those or abstain; it cannot promote a registered item ahead of
them. The agent is optional and never required for progress.

A bounded invocation (initially 30 seconds) prevents a stuck agent from
blocking the daemon. Use the same simple bounded hook runner for the
other scripts. Treat unavailable hooks or invalid output as failures.

## Warnings and notices

A warning is prospective and advisory, not a veto or mandatory grace
period. During light pressure warn the first predicted victim even if
the agent abstains. Warn a selected directory before deleting it when
possible. Emergency deletion does not depend on successful warning.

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
Use LOW for known zero-damage deletions and HIGH for positive or
unknown damage (including unregistered paths). Low valuation priority
does not establish that an item is safe to delete. Hook failures do
not undo successful deletions; report them as failures.

## Development boundary

Test against isolated temporary trees. This design is not authorization
to run a janitor on a live filesystem. Do not add speculative features,
security policies, compatibility layers, or unrequested improvements.
