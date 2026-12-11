$id-4820193756124087
title: Native unified filesystem janitor
date: 2026/12/10
source: @ottojung
kind: requirement

Janise is a native daemon operating on a configured filesystem root, with no
container execution system. It periodically checks available space, initially
every 300 seconds. Warning, light and emergency free-space limits are configurable,
initially 20 GB, 10 GB and 2 GB respectively.

$id-9503784152067291
title: CLI-managed path valuation registration
date: 2026/12/10
source: @ottojung
kind: requirement

Paths and their valuations are registered through the Janise CLI,
not by manually editing the registration file. Items can have optional
notification and warning scripts and metadata. Valuations supply
machine-readable hard estimates and are encouraged to supply explanatory
text. Absence of any applicable registration means exactly a permanent
loss of UNKNOWN, including for system paths. Registrations are retained after
deletion and may name nonexistent paths.

$id-7130090656175662
title: Registered scripts are private copies
date: 2026/12/10
source: @ottojung
kind: requirement

Registration copies the valuation and hook files into Janise's local
store. Each registration owns its copies; copies are never shared
between registrations. Janise runs and deletes only these copies,
never the operator's originals.

$id-0390895992103999
title: Failed valuations fall through to ancestors
date: 2026/12/10
source: @ottojung
kind: requirement

A failed valuation counts as if that registration had no valuation:
the path takes the valuation of the next registered ancestor, so a
failing nested registration can gain protection from its ancestor.
Registering a path may also lower its value below the inherited one.
Only when no registration in the ancestry yields a valuation does the
path count as unregistered, with a permanent loss of UNKNOWN.

$id-3071649825637084
title: Optional agent under light pressure
date: 2026/12/10
source: @ottojung
kind: requirement

When free space is below the light threshold but above the emergency
threshold, Janise uses the configured agent script, if present, to evaluate what to
delete, incorporating valuation output. The agent may decide not to delete
anything or choose a different eligible candidate from the deterministic
ordering. Its complete or partial failure must not block Janise. At
emergency pressure the agent is not invoked. An explicit abstention ends
the wake-up; the next wake-up measures again and skips the agent if
pressure has reached emergency by then.

$id-1628594072836915
title: Iterative recursive deletion
date: 2026/12/10
source: @ottojung
kind: requirement

Select one item at a time, delete the selected path, check available
space again, and reevaluate valuations as needed before selecting
another item. Valuations can depend on the remaining filesystem state.
Deletion first moves the item into a bin on the same filesystem, so
that it disappears from its path atomically, and then removes it from
the bin, recursively when it is a directory. The operator configures the
bin and Janise treats its contents as disposable. Discovery skips entries
on other devices, but recursive deletion of a selected directory may
cross into filesystems mounted beneath it.

$id-7940156283719406
title: Deletion notification urgency
date: 2026/12/10
source: @ottojung
kind: requirement

An optional global notification script receives deletion notifications
with --urgency LOW for ordinary deletions and --urgency HIGH for risky
deletions. Urgency accounts for both permanent loss and reconstruction
cost. Registration may specify a per-item notification script and a
warning script.

$id-7294160835271904
title: Advance warning at the threatened directory
date: 2026/12/10
source: @ottojung
kind: requirement

When Janise predicts that a directory is likely to be deleted soon if
nothing changes except disk pressure, execute its warning script. In the
absence of a custom warning script, create a warning file inside the
directory explaining the anticipated deletion to its owner. Each default
warning gets a fresh randomized name such as
JANISE_WARNING-7f3a12b09c648e25.md, so that routine collisions are
unlikely and one warning does not overwrite another; this is
probabilistic collision avoidance, not a filesystem safety guarantee.
This applies to both registered and unregistered directories, including
system paths.
Prospective warnings apply only to directory candidates; a predicted
file gets none, so a warning file never draws further warnings about
itself. Between the warning and light thresholds, predict and warn without
deleting storage candidates. Warnings are informational, with no
mandatory grace period. Emergency
collection proceeds without advance warnings.

$id-3659281470163825
title: Post-deletion notice at the original path
date: 2026/12/10
source: @ottojung
kind: requirement

After deleting a directory, execute its notification script. By default,
recreate the directory at its original path containing JANISE_NOTISE.md
explaining why it was deleted. This applies to registered and unregistered
directories alike. The per-item notice is distinct from the global
notification with urgency.

$id-1913117857920037
title: Read-only, root-confined valuations
date: 2026/12/11
source: @ottojung
kind: requirement

Valuations are computational queries. They may read files, directories,
links and file status beneath the configured root, but they cannot modify
filesystem contents or obtain access to anything outside the root,
including through symlinks. Ordinary incidental effects of reading, such
as kernel-managed access times, are not modifications. Warning,
notification and agent scripts are trusted native programs with ordinary
process permissions and are not confined.

$id-7840180234629381
title: Instruction-bounded valuations
date: 2026/12/10
source: @ottojung
kind: requirement

Valuations are bounded by metered computational work (interpreter fuel,
approximately executed instructions), not by wall-clock time, so that
slowness under load does not count against them. The limit is
configurable. A valuation that exceeds it must be terminated. A
valuation that blocks without exhausting its fuel is stopped by a
wall-clock backstop. Both are failures, and every failed valuation has
its stored copy deleted, which leaves that registration without a
valuation. Execute the item's warning script or default warning notice
with a message explaining what happened.

$id-2777555455886857
title: Bounded valuation memory and output
date: 2026/12/11
source: @ottojung
kind: requirement

Each valuation's memory, including the native process that runs it, and
its output are bounded by configurable limits, and Janise never captures
unbounded output from a valuation or the agent. Exceeding the memory or
output limit is a failure like any other, so the stored module is
deleted. Resource failures are never reported as fuel exhaustion.

$id-9408020836093692
title: Space negotiation through the agent
date: 2026/12/10
source: @ottojung
kind: requirement

Valuations are encouraged to explain in their text why their item
occupies so much space, for example a checkout whose rebuildable build
outputs are large; there is no separate field for it. The agent
receives these explanations and may ask Janise to warn an item's owner,
opening a negotiation about its footprint. Each path receives at most one
such warning per wake-up, so repeated requests cannot keep producing
warning files that collection then deletes instead of making progress.

$id-6628401066299622
title: Self-damage is an accepted risk
date: 2026/12/10
source: @ottojung
kind: requirement

Deleting files that Janise, its hooks or valuations depend on is an
accepted risk. Janise adds no protection for its dependencies beyond
ordinary registrations.

$id-3187046295810362
title: Avoid unnecessary work during collection
date: 2026/12/10
source: @ottojung
kind: requirement

When a candidate is known to have negligible value, do not inspect
access times or calculate its directory size to decide whether to
delete it. Use cheap information first and perform additional work
only when it is needed for the decision. When a candidate is already known
to have the lowest possible value, select it without running unrelated
valuations, and stop valuing once a candidate is established as lowest;
this efficiency takes precedence over a single global path order among
equally low candidates. Remeasure available space
after deletion rather than predicting reclaimed bytes unnecessarily.
Do not traverse the filesystem when free space meets the warning threshold or descend
into a subtree merely to enumerate candidates when the whole subtree
is a candidate. Avoid repeated failed deletions within a wake-up.
Tests must verify that unnecessary expensive operations are skipped.

$id-5839172460815397
title: Nested registrations and inherited value
date: 2026/12/10
source: @ottojung
kind: requirement

Allow nested registrations including the filesystem root. Every path
inherits the valuation of its most specific registered ancestor,
including itself. A more specific registration overrides the inherited
valuation. Recursive deletion must account for nested registrations
and must not inadvertently delete a more valuable registered region.
Support infinite value, inherited like other valuations, with more
specific registrations able to override it.

$id-2498063715268401
title: Janise follows the ordinary valuation policy
date: 2026/12/10
source: @ottojung
kind: requirement

Janise's own files are subject to ordinary registration and valuation
rules. Operators arrange their preservation by registration or by
placing them outside the managed filesystem.

$id-7164038295162078
title: Configuration and registry lifecycle
date: 2026/12/10
source: @ottojung
kind: requirement

Use XDG configuration and data locations. Reload configuration and
registrations at every wake-up. Only one daemon may operate on a
registry. Initialize the registry explicitly with `janise init`.
An unreadable or unparseable registry must abort collection rather
than being treated as an empty one; a readable registry with no items is
empty. Completed registration changes take effect before the
next deletion. Failed notification hooks must not interrupt collection.

$id-6318407251926384
title: Bounded hook execution and ordinary logging
date: 2026/12/10
source: @ottojung
kind: requirement

Specify hook working directory, arguments, environment and a configurable
wall-clock timeout shared by hooks, the agent and the valuation backstop.
Terminate timed-out invocations together with their subprocesses.
Log to ordinary stdout/stderr, leaving persistence to the service
supervisor.

$id-9056372841527601
title: General acceptance invariants
date: 2026/12/10
source: @ottojung
kind: requirement

Verify arbitrary-depth nested valuation inheritance, infinite-value
exclusion, termination when sufficient space is recovered, progress
without the agent in emergency mode, short-circuiting expensive work,
and behavior after failed deletions and scripts. All destructive tests
operate on isolated temporary filesystem fixtures.

$id-9957304316331907
title: Lossless filesystem paths
date: 2026/12/11
source: @ottojung
kind: requirement

Janise handles every Linux path exactly, including names that are not
valid UTF-8. Wherever a path crosses a text boundary (the registry, the
agent's input and answer, listings and diagnostics), one simple reversible
encoding keeps readable Unicode as it is and escapes the escape character
and every byte that is not valid UTF-8. Paths the agent names decode to
exact candidate paths and pass the same candidate checks as any other.

$id-4805065812257921
title: Unknown loss and missing registrations
date: 2026/12/11
source: @ottojung
kind: requirement

A permanent loss of UNKNOWN is ordered above NONE and below every other
permanent loss. A missing registration means exactly a permanent loss
of UNKNOWN. A valuation that failed is deleted, so its path is valued
as if that registration were missing: by the nearest valued ancestor,
or as UNKNOWN through this rule when there is none.

$id-1365357692741979
title: Registration runs its valuation
date: 2026/12/11
source: @ottojung
kind: requirement

`janise register` runs the valuation on the path during the register
call. If the valuation fails, registration fails completely and records
nothing.
