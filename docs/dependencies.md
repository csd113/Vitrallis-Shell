# Rust toolchain and dependency policy

The workspace uses edition 2024, Cargo resolver 3 and `rust-version = "1.101.0"`.
`rust-toolchain.toml` pins Rust **1.101.0** with rustfmt and Clippy. CI checks
1.101.0 to verify the declared minimum and latest `stable` to catch future changes.
Use the declared MSRV as the compatibility floor for the workspace. After each
stable release, install its exact version with rustup, update the host/CI/container pins
together, and pass canonical host, Linux container and ARMv7 validation before
advancing the release compiler. Do not change the global rustup default or add
background update jobs. Workspace packages inherit `version`,
`edition`, `rust-version` and shared dependencies.

## Linux status controls

The Shell uses the Linux-only `dbus` and `alsa` bindings to watch the system
bus and mixer without launching command-line clients. Native and cross builds
need target pkg-config metadata for SDL2, dbus-1 and alsa. On 32-bit glibc,
alsa-sys also needs a target C compiler and headers to check the time ABI.

## Dependency review (2026-12-20)

Eleven of the twelve direct registry dependencies use their newest non-yanked stable
release. SDL2 uses the newest stable patch compatible with the ARMv7 build.
The manifest records those versions as minimum compatible requirements; the
lockfile fixes the exact resolved graph for release and CI builds.

| Dependency | Selected stable release | Features / purpose |
| --- | --- | --- |
| sdl2 | 0.38.1 | `use-pkgconfig`; SDL2 supplied by the operating system |
| font8x8 | 0.3.1 | Unicode tables only; defaults disabled |
| libc | 0.2.192 | POSIX boundary in the shared native crate, Terminal and Shell |
| vt100 | 0.18.1 | ANSI/VT terminal state |
| serde_json | 1.0.157 | Bounded JSON input |
| serde | 1.0.230 | Recursive duplicate-key-rejecting JSON visitor |
| toml | 1.2.3+spec-1.1.0 | `std`, `parse`, `serde`; defaults disabled |
| semver | 1.0.28 | Standard version precedence |
| sha2 | 0.11.3 | Streaming SHA-256; defaults disabled |
| png | 0.18.1 | Bounded icon decoding and validation |
| alsa | 0.12.2 | Linux mixer |
| dbus | 0.9.12 | Linux system bus |

The review checked direct and locked transitive versions against the live
crates.io index, including newer semver-incompatible releases. The workspace,
Smithay 0.7.1 compositor and Arti 2.9.0 companion locks contain 60, 124 and
720 registry entries respectively. After Cargo resolution, 7, 48 and 157
entries respectively have a newer stable release outside the selected graph.
No registry version in the refreshed locks was yanked. The compositor uses font8x8 0.3.1.
Keep the standalone locks separate to respect each upstream feature set.

Declared license expressions and the verbatim notice texts for these
dependencies, the shared Arti executable and recorded artwork provenance are
in the [dependency license inventory](dependency-licenses.md) and
[third-party notices](../THIRD_PARTY_NOTICES.md).

vt100 0.18.1 represents terminal dimensions with `NonZeroU16`. Vitrallis passes the
same bounded dimensions from display geometry to the parser and PTY. When rows
shrink or grow, vt100 now moves lines between the screen and scrollback.

Sources: [crates.io index](https://index.crates.io/config.json),
[SDL2 0.38.1](https://docs.rs/crate/sdl2/0.38.1),
[vt100 0.18.1](https://docs.rs/crate/vt100/0.18.1).

## Upstream transitive constraints

`sdl2-sys` 0.39.0 fails to compile on `armv7-unknown-linux-gnueabihf`. Its
pre-generated bindings use 64-bit layout assertions for types including
`SDL_Locale` (8 bytes on ARMv7 against an assertion of 16). A locked release build
with Debian 12 SDL2 2.26.5 produced 24 E0080 errors. Keep `sdl2` and `sdl2-sys` together at 0.38.1 to retain the current
ARMv7 `use-pkgconfig` build with system SDL2 and no binding generation step.

| Dependency retained | Newest stable | Required by |
| --- | --- | --- |
| bitflags 1.3.2 | 2.13.2 | SDL2 0.38.1 requires 1.x; PNG uses 2.x alongside it |
| miniz_oxide 0.8.9 | 0.9.1 | PNG 0.18.1 requires 0.8; flate2 uses the latest 0.9 alongside it |
| version-compare 0.1.1 | 0.2.2 | SDL2-sys 0.38.1 has a 0.1 build dependency |
| windows-sys 0.61.2 / windows-link 0.2.1 | 0.101.0 | DBus declares windows-sys 0.61 for Windows, which requires windows-link 0.2 |

Cargo cannot replace the retained transitive entries with incompatible versions
without upstream changes.
SDL3 would change the validated native SDL2 ABI and is a separate migration.

`clippy.toml` allows duplicate versions only for **bitflags** and **miniz_oxide**,
using Clippy's [allowed-duplicate-crates configuration](https://doc.rust-lang.org/clippy/lint_configuration.html#allowed-duplicate-crates).
Remove each exception when upstream requirements converge. Avoid forks or unused
direct dependencies to force incompatible transitive upgrades.

Compression uses the pure Rust miniz backend. The lockfile includes `zlib-rs`
0.6.10 through an optional PNG/flate2 feature that the workspace leaves disabled.

Reproduce the review after manifest changes:

```sh
cargo upgrade --dry-run --incompatible allow --pinned allow --ignore-rust-version
cargo update
cargo outdated --workspace
cargo tree --workspace --duplicates
cargo tree --workspace --edges features
cargo audit
sh scripts/validate.sh
```

Review the regenerated lockfile and upstream requirements. Release and CI builds
use `--locked`.

## Build tools and external code

There are no owned pip/npm dependency manifests, Git Cargo dependencies or
third-party build-script dependencies. Python scripts use the standard library.
Device and simulator Python/Tk, SDL2, Debian packages and optional host
cargo-zigbuild/Zig installations are environment prerequisites, not owned Cargo
dependency pins. This refresh does not upgrade global or device packages.

CI's only external action, [actions/checkout 7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1),
was verified as the latest release and remains pinned to its full commit SHA.
The release job starts from `rust:1.100.0-bookworm` and installs and selects
1.101.0 explicitly. The Debian glibc
2.36 / SDL2 2.26.5 and ARMv7 hard-float contracts remain unchanged.

The bundle builds **Arti 2.9.0** from the checksum-verified publisher archive
and the [companion Cargo lock](../scripts/arti.Cargo.lock). To refresh dependencies,
run `cargo update` in the extracted publisher crate, copy the refreshed lock into
`scripts/arti.Cargo.lock`, and validate both Linux targets and their notices.
The historical 1.0.4 updater required an exact 2.7.0 executable. Keep that
release intact. Current clients accept stable Arti 2.x from 2.7.0 with the
required proxy interface. The publisher checksum and release lock remain
independent of that compatibility rule.

### Frozen X11 assistant

The release job reads the workspace manifest, workspace lock, Arti source
pin and Arti lock from the [reviewed X11 checkpoint](https://github.com/csd113/Vitrallis-Shell/commit/aab042447c2f2be3e8e01315cc2c6a818cfeee6f).
Keep that commit reachable. The assistant embeds the pin of the newly
built Wayland payload. Its own dependency set stays separate. Before a
subsequent tag, review the assistant inputs for the new version and repeat
the 1.0.6 Settings test. A version mismatch must fail packaging.

Before building the X11 assistant and Arti, the release workflow applies
[the Serde lockfile patch](../scripts/bridge-serde.patch) to both checkpoint
locks. It changes only serde, serde_core and serde_derive to 1.0.230 and
serde_json to 1.0.157, retaining the approved source, versions of all other
crates and feature sets. A patch conflict or an inconsistent lock stops the
build. Audit the **patched** locks, including the separate companion lock.

The patch removes the yanked Serde releases and addresses
[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html),
[RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html)
and [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html).
The X11 workspace passed the audit. Both Arti locks still have the two
vulnerabilities and maintenance warnings below.

### Advisory review

Run `cargo audit --file` for each of the three locks. The workspace passed.
The compositor has two warnings via Smithay's cgmath 0.18.0 dependency,
[maintenance](https://rustsec.org/advisories/RUSTSEC-2026-0196.html) and
[column swapping](https://rustsec.org/advisories/RUSTSEC-2026-0197.html).
No patched version was available.

Arti's lock fails audit for [rsa 0.9.10](https://rustsec.org/advisories/RUSTSEC-2023-0071.html)
and [crypto-bigint 0.5.5](https://rustsec.org/advisories/RUSTSEC-2026-0387.html).
The fixes require different dependency lines (0.10+ and 0.7.6+ respectively).
The selected ARMv7 and x86-64 release feature trees include rsa and omit
crypto-bigint. Both trees include humantime and the paste proc macro.
The remaining maintenance warnings cover async-std, both bincode versions,
chrono and pin-utils in the full lock. Review these before distribution.
The earlier SQLite advisory no longer appears with libsqlite3-sys 0.40.0.

## Application dependency boundaries

The updater and App Center share semver, SHA-256 and PNG validation. Networking
uses optional system `/usr/bin/curl`, avoiding an HTTP/TLS dependency stack.
App Center parses the complete manifest v1 TOML grammar, rejects duplicate keys
and validates types. Runtime Python is probed only for applications that require
it, using system Python or an app-local virtual environment.

`vitrallis-native` shares SDL2, font8x8 and SHA-256 for bounded Notepad save-conflict
checks. Native applications add no GUI framework, async runtime, HTTP stack,
Python runtime or embedded server. The shell retains `unsafe_code = "forbid"`.
The shared crate and Terminal use a small documented libc boundary for exclusive
rename/no-follow flags, socket ownership, PTYs, polling and controlling terminals.
An owned child guard kills/reaps on early failure and shutdown; the post-fork
callback performs only documented async-signal-safe calls.

Terminal's vt100 parser uses vte 0.15.0, unicode-width 0.2.3 and arrayvec 0.7.9.
The adapter caps control strings at 4 KiB and discards excess through their
terminator. Replies, scrollback, geometry and PTY queues have separate bounds.
The upstream parser remains part of the dependency trust boundary. The focused
POSIX adapter avoids the additional process abstractions and dependencies of
portable-pty. No native library beyond SDL2 and POSIX libc/libutil is required.

Resource measurements are recorded in
[native validation](devices/pocketchip/history/native-validation.md).
