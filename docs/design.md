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
- Is the warning hook informational, a grace period, or a veto? When
  should global and per-item notification hooks run and with what arguments?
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
