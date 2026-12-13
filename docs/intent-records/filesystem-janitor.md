$id-4820193756124087
title: Native unified filesystem janitor
date: 2026/12/10
source: @ottojung
kind: requirement

Janise is a native daemon operating beneath one configured namespace root,
with no container execution system. It discovers reachable filesystems and
periodically checks their available space independently.

$id-0366818549622209
title: Configurable free-space limits
date: 2026/12/10
source: @ottojung
kind: requirement

Warning, light and emergency free-space limits are configurable and apply
independently to each reachable filesystem. Use measured available bytes
to trigger emergency purging. For non-emergency decisions, add the estimated
allocated bytes reclaimable from that filesystem's current bin contents to
the measured available bytes. A rename into the bin does not free space.

$id-9503784152067291
title: CLI-managed path registration
date: 2026/12/10
source: @ottojung
kind: requirement

Paths are registered through the Janise CLI, not by manually editing the
registry. A registration names a path and its valuation, and
optional notification and warning scripts.

$id-3573029065589462
title: Registrations may name missing paths
date: 2026/12/10
source: @ottojung
kind: requirement

Registrations may name paths that do not exist.

$id-2039625825726006
title: SQLite state database
date: 2026/12/11
source: @ottojung
kind: requirement

Janise keeps its registrations in a SQLite state database, shared by
the CLI and the daemon.

$id-3688126159301529
title: Registration listing
date: 2026/12/11
source: @ottojung
kind: requirement

The CLI lists the registrations in the state database.

$id-2642914461831916
title: Retention of deleted paths' registrations
date: 2026/12/11
source: @ottojung
kind: requirement

When Janise moves a registered path out of its live location, the
registration and its stored
files stay in the state database until the path has been idle for a
configurable retention period, and are then removed. Registering the
path again ends the retention.

$id-0972691082099455
title: Activity restarts retention
date: 2026/12/11
source: @ottojung
kind: requirement

Any sign of activity at a deleted registered path restarts its retention
period, including new files under the path and the removal of Janise's
deletion notice.

$id-1384549279047045
title: Valuation output
date: 2026/12/11
source: @ottojung
kind: requirement

Valuations supply machine-readable hard estimates and are encouraged to
supply explanatory text. That text is also where a valuation explains
why its item occupies so much space, for example a checkout whose
rebuildable build outputs are large; there is no separate field for it.

$id-7130090656175662
title: Registered scripts are private copies
date: 2026/12/10
source: @ottojung
kind: requirement

Registration copies the valuation and hook files into Janise's local
store. Each registration owns its copies; copies are never shared
between registrations. Janise runs and deletes only these copies,
never the operator's originals.

$id-1365357692741979
title: Registration runs its valuation
date: 2026/12/11
source: @ottojung
kind: requirement

`janise register` runs the valuation on the path during the register
call. If the valuation fails, registration fails completely and records
nothing.

$id-4805065812257921
title: Unknown loss and missing registrations
date: 2026/12/11
source: @ottojung
kind: requirement

A permanent loss of UNKNOWN is ordered above NONE and below every other
permanent loss. A missing registration means exactly a permanent loss
of UNKNOWN, including for system paths.

$id-0390895992103999
title: Failed valuations count as UNKNOWN
date: 2026/12/11
source: @ottojung
kind: requirement

A path whose nearest registration's valuation failed has a permanent
loss of UNKNOWN in the deterministic order, whatever its ancestors'
valuations, infinite ones included, so its ancestors give it no
protection there. The agent may weigh the ancestors more carefully.

$id-0835203114797817
title: Failed valuations are deleted and reported
date: 2026/12/10
source: @ottojung
kind: requirement

Every failed valuation has its stored copy deleted, which leaves that
registration without a valuation. Janise executes the item's warning
script or default warning notice with a message explaining what
happened.

$id-3071649825637084
title: Optional agent under light pressure
date: 2026/12/10
source: @ottojung
kind: requirement

Under light pressure, the configured agent may recommend one eligible
candidate to move to the bin. It cannot abstain or veto collection.
A missing, malformed, failed or ineligible recommendation uses the
deterministic candidate. By default the agent is not invoked at emergency
pressure; the bin purge order never depends on the agent.

$id-1628594072836915
title: Iterative deletion
date: 2026/12/10
source: @ottojung
kind: requirement

Select one item at a time. Remeasure available space after each deletion;
recalculate effective space after each move. Reevaluate valuations as needed
before selecting another item. Valuations can depend on filesystem state.

$id-0777749426163231
title: Deletion through a bin
date: 2026/12/10
source: @ottojung
kind: requirement

First move selected items into an automatically placed Janise-owned bin on
the same mount. Above emergency pressure, leave those items there for manual
recovery. At emergency pressure, permanently remove eligible binned items
before considering any unbinned item on that filesystem, ordering binned
items by the effective registration valuation retained at staging time.
Recheck measured free space before deciding whether to purge more. Never
bypass the bin by deleting a selected unbinned candidate directly.

Bin locations are not configurable. Try to initialize eligible bins on
daemon startup and real wake-ups. Prefer the mount root in the managed
namespace; when unavailable, use a sibling bin on the selected item's mount.
Dry runs leave bin contents and records unchanged.

$id-4223707758291056
title: Independent filesystem budgets and mount boundaries
date: 2026/12/10
source: @ottojung
kind: requirement

Discover reachable mounts beneath the configured root. Mounts sharing a
filesystem share a pressure and reclamation budget, without counting aliased
data twice. Collection acts only on the pressured filesystem, never selects
a mount point itself or a directory containing another mount, and never
recursively deletes across mount boundaries. Inaccessible or read-only mounts
must not block collection on other mounts.

$id-7940156283719406
title: Deletion notification urgency
date: 2026/12/10
source: @ottojung
kind: requirement

An optional global notification script receives deletion notifications
with --urgency LOW for ordinary deletions and --urgency HIGH for risky
deletions. Urgency accounts for both permanent loss and reconstruction
cost.

$id-1129314239559631
title: Warning-only pressure band
date: 2026/12/10
source: @ottojung
kind: requirement

Between the warning and light thresholds, Janise predicts and warns
without deleting storage candidates.

$id-7294160835271904
title: Advance warning at the threatened directory
date: 2026/12/10
source: @ottojung
kind: requirement

When Janise predicts that a directory is likely to be deleted soon if
nothing changes except disk pressure, execute its warning script. In the
absence of a custom warning script, create a warning file inside the
directory explaining the anticipated deletion to its owner.
This applies to both registered and unregistered directories, including
system paths.
Prospective warnings apply only to directory candidates; a predicted
file gets none, so a warning file never draws further warnings about
itself. Warnings are informational, with no mandatory grace period.
Emergency collection proceeds without advance warnings.

$id-6290864100770480
title: Default warnings accumulate without duplicates
date: 2026/12/11
source: @ottojung
kind: requirement

Default warning files accumulate, deduplicated: a distinct warning never
overwrites another, and a repeated one adds nothing. Each warning
message includes its date.

$id-3659281470163825
title: Post-deletion notice at the original path
date: 2026/12/10
source: @ottojung
kind: requirement

After moving a directory into the bin, execute its notification script; by
default write JANISE_NOTISE.md at the original location. A staging notice
clearly says the item was moved rather than deleted, gives its original and
actual bin paths, and explains how to move it back while it remains there.
It also warns that an artificially high valuation can leave the item
unbinned until emergency, when its deletion may be permanent.
If the item was purged immediately, explain the deletion instead. These
defaults apply to unregistered directories too. The per-item notice is
distinct from the global notification with urgency.

$id-1913117857920037
title: Read-only, root-confined valuations
date: 2026/12/11
source: @ottojung
kind: requirement

Valuations are computational queries. They may read files, directories,
links and file status beneath the configured root, but they cannot modify
filesystem contents or obtain access to anything outside the root,
including through symlinks. Ordinary incidental effects of reading, such
as kernel-managed access times, are not modifications.

$id-2160570879896905
title: Hooks are trusted programs
date: 2026/12/11
source: @ottojung
kind: requirement

Warning, notification and agent scripts are trusted native programs with
ordinary process permissions and are not confined.

$id-7840180234629381
title: Instruction-bounded valuations
date: 2026/12/10
source: @ottojung
kind: requirement

Valuations are bounded by metered computational work (interpreter fuel,
approximately executed instructions), not by wall-clock time, so that
slowness under load does not count against them. The limit is
configurable. A valuation that exceeds it is terminated and has failed.
A valuation that blocks without exhausting its fuel is stopped by a
wall-clock backstop, which is also a failure.

$id-2777555455886857
title: Bounded valuation memory and output
date: 2026/12/11
source: @ottojung
kind: requirement

Each valuation's memory, including the native process that runs it, and
its output are bounded by configurable limits, and Janise never captures
unbounded output from a valuation or the agent. Exceeding the memory or
output limit is a failure like any other. Resource failures are never
reported as fuel exhaustion.

$id-9408020836093692
title: Space negotiation through the agent
date: 2026/12/10
source: @ottojung
kind: requirement

The agent receives the valuations' explanations and may ask Janise to
warn an item's owner, opening a negotiation about its footprint. Each
path receives at most one such warning per wake-up, which bounds the
warnings that repeated requests produce within a wake-up.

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
Do not traverse a healthy filesystem for collection decisions or descend
into a subtree merely to enumerate candidates when the whole subtree is a
candidate. Mount discovery and bin eligibility checks may use the cheap
information needed even when the filesystem is healthy. Avoid repeated failed deletions within a wake-up.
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
A registry that cannot be opened or read must abort collection rather
than being treated as an empty one; a readable registry with no items is
empty. Completed registration changes take effect before the
next deletion.

$id-6318407251926384
title: Bounded hook execution
date: 2026/12/10
source: @ottojung
kind: requirement

Specify hook working directory, arguments, environment and a configurable
wall-clock timeout shared by hooks, the agent and the valuation backstop.
Terminate timed-out invocations together with their subprocesses.
Failed notification hooks must not interrupt collection.

$id-3599393449071588
title: Ordinary logging
date: 2026/12/10
source: @ottojung
kind: requirement

Log to ordinary stdout/stderr, leaving persistence to the service
supervisor. Report the start and elapsed time of candidate discovery,
valuation, directory sizing and agent consultation. After each successful
live deletion, measure and log the filesystem’s available bytes.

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
valid UTF-8. Wherever a path crosses a text boundary (the agent's input
and answer, listings and diagnostics), one simple reversible
encoding keeps readable Unicode as it is and escapes the escape character
and every byte that is not valid UTF-8. Paths the agent names decode to
exact candidate paths and pass the same candidate checks as any other.

$id-1336151680351757
title: Configuration without defaults
date: 2026/12/11
source: @ottojung
kind: requirement

Every configuration value must be set; Janise supplies no default
values. A setting that is not needed, such as an unused script, is set
to null.

$id-1910122335465533
title: Dry run
date: 2026/12/11
source: @ottojung
kind: requirement

`janise run --dry` reports what Janise would stage, purge or warn about,
and why, without changing anything. Simulate stage credit separately from
free space and use the same agent policy as a live run.

$id-7613952874061823
title: Durable automatic bin records
date: 2026/12/11
source: @ottojung
kind: requirement

Record a fresh, nonexistent bin path in SQLite before creating the directory.
Reuse verified owned bins across wake-ups and remove a record only when its
bin is confirmed absent. Before each move, persist the exact original path
and the effective registration valuation. A wake-up is not permission to
purge old binned items. Unverified bin contents are not reclaimed. Never
adopt unrelated directories or remove contents from replacement mounts.

$id-9695726030377343
title: One wake-up unless daemon mode is requested
date: 2026/12/11
source: @ottojung
kind: requirement

`janise run` performs one wake-up and exits. `--daemon` repeats wake-ups
at the configured interval. `--dry` is independent of `--daemon` and
previews each wake-up without making changes.

$id-2156924630390397
title: Valuations can propose one relative deletion target
date: 2026/12/11
source: @ottojung
kind: requirement

A finite valuation may provide one `subpath` relative to its input path.
Omitting it or returning "." proposes the whole item subject to existing
boundaries. Discovery considers each mount location once before its
interior regions. It never represents the same governed mount contents
as both its root and separate candidates. A valuation stays within its
discovered region and cannot enlarge it. Its recovery time and permanent
loss describe only the proposed target. An invalid proposal is UNKNOWN for the ordinary parent
region and does not remove any protections. Janise reevaluates after
each live deletion, with no special cases for particular paths.

$id-7573709143223411
title: Interactive approval before deletion
date: 2026/12/12
source: @ottojung
kind: requirement

An interactive run asks before deleting a selected path. Approve the path,
skip the governing registration for this run, choose the whole parent path
instead of a proposed subpath, or stop. The parent choice preserves normal
registration and mount boundaries. It does not unregister the path or use
the subpath valuation to claim a whole-parent risk estimate. End of input
stops without approval. Interactive runs require approval to purge an existing bin entry and do not
expire registration stores or remove failed stored valuations.
Explicit interactive critical mode keeps asking after its free-space limits
are satisfied. Other collection modes still honor their pressure limits.
