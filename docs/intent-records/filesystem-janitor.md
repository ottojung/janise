$id-4820193756124087
title: Native unified filesystem janitor
date: 2026/12/10
source: @ottojung
kind: requirement

Janise is a native daemon operating on a configured filesystem root, with no
container execution system. It periodically checks available space, initially
every 300 seconds. Light and emergency free-space limits are configurable,
initially 10 GB and 2 GB respectively.

$id-9503784152067291
title: CLI-managed path valuation registration
date: 2026/12/10
source: @ottojung
kind: requirement

Paths and their valuation scripts are registered through the Janise CLI,
not by manually editing the registration file. Items can have optional
notification and warning scripts and metadata. Valuation scripts supply
machine-readable hard estimates and are encouraged to supply explanatory
text. Unregistered paths have the lowest semantic value, including
unregistered system paths.

$id-3071649825637084
title: Optional agent under light pressure
date: 2026/12/10
source: @ottojung
kind: requirement

When free space is below the light threshold but above the emergency
threshold, Janise may use the configured agent script to evaluate what to
delete, incorporating valuation output. The agent may decide not to delete
anything. Its complete or partial failure must not block Janise. At
emergency pressure the agent is not invoked.

$id-1628594072836915
title: Iterative recursive deletion
date: 2026/12/10
source: @ottojung
kind: requirement

Select one item at a time, recursively delete the selected path when it is
a directory, check available space again, and reevaluate valuations as
needed before selecting another item. Valuations can depend on the
remaining filesystem state.

$id-7940156283719406
title: Deletion notification urgency
date: 2026/12/10
source: @ottojung
kind: requirement

An optional global notification script receives deletion notifications
with --urgency LOW for ordinary deletions and --urgency HIGH for risky
deletions. Registration may specify a per-item notification script and a
warning script. The exact warning and notification hook contract remains
to be specified.
