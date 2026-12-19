# Rust toolchain and dependency policy

The workspace uses edition 2024, Cargo resolver 3 and `rust-version = "1.100.1"`.
`rust-toolchain.toml` pins Rust **1.100.1** with rustfmt and Clippy. CI checks
1.100.1 to verify the declared minimum and latest `stable` to catch future changes.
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

## Dependency review (2026-11-27)

Nine of the ten direct registry dependencies use their newest non-yanked stable
release. SDL2 uses the newest stable patch compatible with the ARMv7 build.
The manifest records those versions as minimum compatible requirements; the
lockfile fixes the exact resolved graph for release and CI builds.

| Dependency | Selected stable release | Features / purpose |
| --- | --- | --- |
| sdl2 | 0.38.1 | `use-pkgconfig`; SDL2 supplied by the operating system |
| font8x8 | 0.3.1 | Unicode tables only; defaults disabled |
| libc | 0.2.191 | POSIX boundary in the shared native crate, Terminal and Shell |
| vt100 | 0.18.1 | ANSI/VT terminal state |
| serde_json | 1.0.154 | Bounded JSON input |
| serde | 1.0.229 | Recursive duplicate-key-rejecting JSON visitor |
| toml | 1.2.3+spec-1.1.0 | `std`, `parse`, `serde`; defaults disabled |
| semver | 1.0.28 | Standard version precedence |
| sha2 | 0.11.2 | Streaming SHA-256; defaults disabled |
| png | 0.18.1 | Bounded icon decoding and validation |

The review checked direct and locked transitive versions against the live
crates.io index, including newer semver-incompatible releases.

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
`SDL_Locale`. Keep `sdl2` and `sdl2-sys` together at 0.38.1 to retain the current
ARMv7 `use-pkgconfig` build with system SDL2 and no binding generation step.

| Dependency retained | Newest stable | Required by |
| --- | --- | --- |
| bitflags 1.3.2 | 2.13.2 | SDL2 0.38.1 requires 1.x; PNG uses 2.x alongside it |
| miniz_oxide 0.8.9 | 0.9.1 | PNG 0.18.1 requires 0.8; flate2 uses the latest 0.9 alongside it |
| version-compare 0.1.1 | 0.2.1 | SDL2-sys 0.38.1 has a 0.1 build dependency |

Cargo cannot replace the retained transitive entries with incompatible versions
without upstream changes.
SDL3 would change the validated native SDL2 ABI and is a separate migration.

`clippy.toml` allows duplicate versions only for **bitflags** and **miniz_oxide**,
using Clippy's [allowed-duplicate-crates configuration](https://doc.rust-lang.org/clippy/lint_configuration.html#allowed-duplicate-crates).
Remove each exception when upstream requirements converge. Avoid forks or unused
direct dependencies to force incompatible transitive upgrades.

Compression uses the pure Rust miniz backend. The lockfile includes `zlib-rs`
0.6.9 through an optional PNG/flate2 feature that the workspace leaves disabled.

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
1.100.1 explicitly. The Debian glibc
2.36 / SDL2 2.26.5 and ARMv7 hard-float contracts remain unchanged.

The bundle builds **Arti 2.9.0** from the checksum-verified publisher archive
and the [companion Cargo lock](../scripts/arti.Cargo.lock). To refresh dependencies,
run `cargo update` in the extracted publisher crate, copy the refreshed lock into
`scripts/arti.Cargo.lock`, and validate both Linux targets and their notices.
It does not use the unmodified upstream lock. This lets an already-installed
1.0.4 updater verify the genuine 2.7.0 version and install the bridge. The
new updater accepts stable Arti 2.x releases from 2.7 when the required proxy
interface is present. This is not a promise of future major-version compatibility.

The bridge updates Rustls, WebPKI, ctutils, URL and the Zstandard crates without
altering Arti source or its selected features. Both ARMv7 and x86-64 graphs retain
three advisory findings for bundled SQLite, RSA and crypto-bigint. Their scope
and limitations are described in the [release notes](releases.md#compatibility-and-security).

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

Terminal's vt100 parser uses vte 0.15.0, unicode-width 0.2.3 and arrayvec 0.7.8.
The adapter caps control strings at 4 KiB and discards excess through their
terminator. Replies, scrollback, geometry and PTY queues have separate bounds.
The upstream parser remains part of the dependency trust boundary. The focused
POSIX adapter avoids the additional process abstractions and dependencies of
portable-pty. No native library beyond SDL2 and POSIX libc/libutil is required.

Resource measurements are recorded in
[native validation](devices/pocketchip/history/native-validation.md).
