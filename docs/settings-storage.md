# Settings and storage

The home menu lists eight large options: **Display & Sound**, **Date & Time**,
**Wireless Network**, **Background Apps**, **Storage**, **Screen & Startup**, **Software
Updates** and **About**. Each is one Enter press away, arrows move between them,
and Escape only leaves Settings from the home menu. Open **Settings → Storage**
with touch or the arrow keys and Enter. Escape returns one level, so it steps out
of a category rather than out of Settings. Power and software installation
confirmations still start on Cancel.

The overview measures the filesystem mounted at `/`, displaying capacity, used
bytes, space available to the user, percentage used, and a static usage bar.
Available space can be smaller than total minus used because filesystems reserve
space. Sizes use decimal B/KB/MB/GB. On Unix, app sizes use allocated filesystem
blocks, including directory allocation; sparse files therefore reflect allocated
space rather than their apparent length. Filesystem compression, snapshots and
shared extents can make filesystem totals differ from file allocation estimates.

## Ownership and classification

Launcher discovery and accounting use the same validated installed-manifest
inventory in App Center. Python and Rust manifests use the same accounting
path, including Rust packages for another architecture that cannot run on the
current host. No application code is executed to obtain storage information.

For each installed app, the scanner measures:

- Installed files listed in its local receipt.
- Private runtimes inside `runtime` or `.venv`.
- Python caches in `__pycache__`, plus the app's XDG cache.
- User documents in `<Documents>/Apps/<stable-app-id>/Data/Documents/` for new managed apps, or the retained legacy and bundled app-data location.
- Internal settings/state under the app's AppData root, other installation
  files and transaction backups. Managed launchers and verified desktop entries
  are attributed to application files.

Bundled Terminal, Notepad and Files appear alongside installed packages. Notepad
uses its canonical documents directory for new saves; explicitly selected paths
remain under the user's control. The launcher exports `VITRALLIS_APP_ID`, `VITRALLIS_APP_DIR`,
`VITRALLIS_APP_DATA_DIR` and `VITRALLIS_DOCUMENTS_DIR` for managed packages.
Bundled utilities receive app identity and data/document locations. These variables
do not redirect XDG configuration or caches, nor override an application's
explicit output path.

Carousel (`io.vitrallis.mediacarousel`) keeps settings and library metadata in
its AppData directory, with `media` and `uploads` classified as user data.
Its disposable XDG cache is measured separately. AppData retained after uninstall
appears in **Retained app data**; it is not attributed to a replacement package.

An app without a valid receipt still appears, but its classification is marked
incomplete. Missing manifests are treated like App Center discovery: leftover
files are retained data, not an installed application. Invalid manifests produce
an explicit incomplete-list warning. Missing optional data directories mean zero
bytes; failed reads and missing required roots mean an unavailable or partial
size. `>=` marks a partial byte count. Apps sort by measured bytes, largest first;
unknown zero-byte entries appear after measured entries. In Storage details, a failed
row identifies the reason when known, and Refresh can retry without leaving the
view. Empty known locations show 0 B.

The additional details measure the running shell executable, App Center catalog
and presentation caches, retained app data, manager state/backups, and the defined
Vitrallis data/configuration directories. Already-attributed roots and hard-linked
files are excluded from subsequent categories. Shared files are attributed once
in stable app-ID order; a later app does not add another copy to its size.

The app total may include explicit locations on separate volumes. The estimate
for **Other on / (est.)** subtracts only allocation on the root filesystem's
device. It includes system software, unclassified files, and filesystem overhead;
it is not a claim that those bytes can be deleted. There is no recursive scan of
`/`, arbitrary home folders, shared system libraries, or generic log/temp folders.
Data written outside known managed locations cannot be attributed reliably and
is not included in app sizes. Symlink targets and nested mounts are never scanned.

## Scheduling and limits

Storage opens immediately. The existing bounded system-command runner queries
`df -kP /` with a two-second deadline. One background worker then scans owned
locations. Rendering and input only read snapshots and a nonblocking channel.
There are no storage timers, animations, deletion controls or notifications.

Snapshots persist across Settings visits. Opening Storage after two minutes, a
manual Refresh, or an App Center installation/update/removal attempt requests a
new scan. A changed App Center generation cancels and rejects any older in-flight
result. A failed scan shows an error and retains the previous sizes with an
explicit warning; it does not continuously retry. Changes made by external tools
are picked up by Refresh or by reopening after the cache expires.

Traversal streams directory entries and is bounded to 200,000 entries, 64 levels,
and 20 seconds across the scan. Each root also has a 32,000-entry or three-second cap, and the app inventory leaves part of the overall budget for Storage details. Hard-link identity storage is bounded by the same
entry limit. Read failures, files disappearing, nested mounts, and limits produce
partial results. Closing Storage signals cancellation without joining the worker
on the UI thread. Reopening waits for that worker to finish before starting
another. An operating-system filesystem call blocked in the kernel cannot be
forcibly interrupted, but it cannot block Settings rendering or create duplicate
workers.

Low-storage policy is centralized in `storage::LowSpace`: by default, warn at or
below 100 MB available **or** 5% available. The typed policy can be configured by a
consumer without changing rendering. No disk polling is added for this warning.

## Verification

Unit tests cover units, reserved capacity, malformed capacity results, thresholds,
aggregation/sorting, empty and corrupt metadata, Python/Rust ownership, multiple
locations, missing paths, permission/read errors, symlinks, hard links, overlapping
roots, disappearing directories, traversal limits, cache invalidation, single
worker behavior and cancellation. Keyboard/touch tests cover Storage navigation,
refresh, paging and details. Software-rendered screenshot fixtures exercise
480×272 and larger/smaller layouts, including loading/error/empty/partial states.

Optional device usability checks: open Storage while installing an app, leave and
reopen while scanning, refresh after changing app data, navigate every action with
keys and touch, and confirm that unavailable media and low free space do not
freeze input. The logic and layout changes use host-side tests; physical hardware is not a release gate for them.

## Applications and lifecycle

**Settings → Background Apps** controls the global background timeout and a paged
**Keep apps running** checklist. Enter, Space, and tap toggle the focused checkbox.
Checked IDs are saved independently of the timeout. Clock format moved to **Date & Time** and
display/audio controls to **Display & Sound**, so each option lives with the
behaviour it affects. App choices use stable IDs. Timeout is disabled by default,
matching this checkout's previous unlimited background lifetime. Apps marked
**Keep running** are exempt.

Returning to the main menu never stops an application: it moves into the
background and keeps running for as long as the user leaves it there. When a
background timeout is configured, the shell sends one advisory safe-close
request through the existing native inbox and gives the app thirty seconds to
save and exit. If the request is unanswered by then, the shell stops that one app
and reports the count in the lower-left status area. Essential apps and every app
under a disabled (default) timeout are never touched, and explicit termination
with Escape on the highlighted app still stops it immediately.

The Wi-Fi entry opens **Wireless Network Controls**, containing the radio switches,
connection manager and Tor controls. The **Manage [F10]** menu offers
**Move earlier / Move later** for apps and folders. Ordering is stored in the existing folder state by stable
ID; absent IDs remain harmless and newly discovered IDs follow saved items.

Late windows stay attached to the existing process owner. After returning home
or the initial launch wait, background discovery never requests focus or spawns
another copy.
