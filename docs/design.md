# Janise design

## Configuration example

```toml
wake_up_interval = "300 seconds"
space_limit_light = "10GB"
space_limit_emergency = "2GB"
root = "/"
agent_script = "/home/lubko/.local/share/janise/agent.sh"
notification_script = "/home/lubko/.local/share/janise/notify.sh"
```

The two scripts are optional. The limits refer to free space, not used
space. The following illustrates the CLI-managed registry format; it is
not a recommendation to register or delete these actual paths.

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

Proposed CLI: `janise register --path PATH --script SCRIPT`, with options
for the additional registration fields.

## Warning and notification lifecycle

When a directory is likely to be deleted soon, run its warning hook.
The default is to write `$DIRECTORY/JANISE_WARNING.md`, explaining the
anticipated deletion. After successful recursive deletion, run its
notification hook. The default is to recreate the directory with
`$DIRECTORY/JANISE_NOTISE.md`, explaining the actual deletion. Both
defaults also apply to unregistered directories.

The global notification script remains independent and reports the
deletion with `--urgency LOW` or `--urgency HIGH`.

Proposed details, not yet requirements:

- Warning is advisory, not a veto. Predict the likely victims of further
  pressure before they have to be deleted. Do not assume a warning always
  has a lead time: pressure may change abruptly.
- Avoid repeated warnings when the prediction has not materially changed;
  retract or clearly supersede stale warnings if a directory is no longer
  threatened.
- Treat a directory containing only Janise's notice as an already-cleared
  tombstone, rather than selecting it repeatedly and recreating it.
  If ordinary data appears there again, reconsider it normally.
- Only emit a successful deletion notice after the deletion succeeds.
  Preserve enough deletion context to explain the original reason. Notice
  creation or notification failures must not be mistaken for deletion
  failure or success; report their actual outcomes.
- Default notice creation must not follow symlinks or overwrite unrelated
  user files. If the path has been concurrently recreated, do not overwrite
  the replacement. The contract for file and symlink items is still open.

## Proposed semantics (not yet requirements)

- Registration assigns value, rather than granting deletion permission.
  Descendants of a registered directory inherit its valuation boundary.
  An unregistered ancestor of a registered path is not an independent
  recursive deletion candidate; its unregistered branches can be.
  For nested registrations, deleting the parent would also delete the
  child, so account for both or prohibit that candidate.
- The light-pressure agent returns a candidate identifier or an explicit
  abstention; Janise alone performs deletions. A timeout, crash or invalid
  response is not abstention: a bounded deterministic fallback is needed.
- Recheck pressure immediately before and after each deletion, including
  after slow hooks; bypass the agent at emergency pressure. Proposed
  boundary: emergency at or below the emergency limit, light below the
  light limit, otherwise idle.
- Separate physical eligibility from semantic value. Never cross a mount
  boundary or follow symlinks during recursive deletion. The configured
  root itself is not a candidate. Protect the collector's minimal control
  plane so the registry and recovery mechanism survive. The treatment of
  other system paths is a deliberate operator policy, not a hidden
  exception to the lowest-value rule.
- Recheck identity and eligibility at deletion time, use bounded hooks,
  and serialize registry edits and deletion decisions. Measure actual free
  space: logical file sizes, hard links, open files and snapshots do not
  reliably predict reclaimed bytes. Failed valuations are unknown, not
  zero. A failed hook or deletion must not cause an infinite loop.
- A valuation may return JSON with time_cost_of_rerunning,
  expected_damage_if_deleted, determinism_level and explanatory text.
  No particular numerical score or damage scale has been agreed.

## Open questions

- Should a registered path remain registered when it is deleted and later
  recreated? Retaining the registration is a proposed default.
- How far ahead should Janise predict deletion, and how should it update
  or withdraw warnings? What arguments and context should the hooks receive?
- How should notices handle file and symlink items, directory ownership and
  permissions, reserved notice filenames and failed notice creation?
- What makes a deletion risky, including unregistered paths? How should
  missing or failed valuations be ranked during emergency collection?
- Does emergency collection stop at the emergency threshold or continue to
  the light threshold? How much work can a wake-up perform?
- What is the meaning and type of metadata? Is it an arbitrary string,
  a file path, or structured data?
- How should the collector protect its own executable, scripts, registry
  and dependencies if the configured root is the whole filesystem?

No live destructive cleanup is authorized by this design draft. Test the
planner and deletion logic against isolated temporary trees before deployment.
