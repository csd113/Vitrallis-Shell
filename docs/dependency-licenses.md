# Dependency license inventory

The inventory uses the workspace, Wayland and release Arti locks,
and registry metadata and notice files. It includes optional, build and
other-target dependencies. Text IDs identify the upstream source bytes by the
first 16 hexadecimal digits of SHA-256. The [collected texts](../THIRD_PARTY_LICENSES.txt)
retain the wording with normalized line endings and trailing whitespace where
needed.

The separate [Rust binary runtime inventory](rust-runtime-licenses.md) covers
the Rust 1.100.1 standard library and compiler intrinsics. Resolve any missing
notice that applies to a shipped binary before clearing a release.

## Current workspace, compositor and Arti lock refresh

These entries supplement the historical inventory below. They include
optional and other-target dependencies. Where a package omitted a text,
the upstream repository at its recorded source revision was checked for
the compositor. Missing texts still require review before distribution.

| Crate | Version | Cargo license | Text IDs |
| --- | --- | --- | --- |
| android_system_properties | 0.1.7 | MIT OR Apache-2.0 | 216486f29671a426, 80f275e90d799911 |
| anstream | 1.0.1 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anstyle-parse | 1.0.1 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anstyle-query | 1.1.6 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anstyle-wincon | 3.0.12 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| appendlist | 1.4.0 | MIT | 8fa20f0d2c41c256 |
| approx | 0.4.0 | Apache-2.0 | cfc7749b96f63bd3 |
| arti-rpcserver | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| async-fs | 2.3.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-io | 2.7.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-process | 2.6.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-signal | 0.2.15 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-task | 4.8.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| atomic_float | 1.1.0 | Apache-2.0 OR MIT OR Unlicense | fd70607c72987a60, d45b7814016dbdd0, ca2abdf695884c77 |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | a60eea8175145316, 27995d58ad5c1145 |
| aws-lc-rs | 1.20.0 | ISC AND (Apache-2.0 OR ISC) | b50b376e7d24a059 |
| aws-lc-sys | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | 728536b4160e051f |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | a9040321c3712d8f, 98181e7249d0c017 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | a60eea8175145316, 65f94e99ddaf4f5d |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | e3ba223bb1423f0a, 9df9ba60a11af705, 84b34dd7608f7fb9 |
| calloop | 0.14.5 | MIT | 4b71658d3410d813 |
| cgmath | 0.18.0 | Apache-2.0 | cfc7749b96f63bd3 |
| chrono | 0.4.46 | MIT OR Apache-2.0 | 946c9835d8034d24 |
| coarsetime | 0.1.39 | BSD-2-Clause | cf558435a690bea8 |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| const-hex | 1.20.0 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | a9040321c3712d8f, 73b9dc2e79c73089 |
| ctrlc | 3.5.4 | MIT OR Apache-2.0 | 3481c338b8e2760b, 23f18e03dc49df91 |
| ctutils | 0.4.9 | Apache-2.0 OR MIT | cfc7749b96f63bd3, 91585c36e4fb9ab4 |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | b59affd015e517ed, c138726a726ac37b, 01e533bd94e8f1c3 |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | 8173d5c29b4f956d, fb252fecf98d9af8 |
| drm | 0.14.1 | MIT | 23f18e03dc49df91 |
| drm-ffi | 0.9.1 | MIT | 23f18e03dc49df91 |
| drm-fourcc | 2.2.0 | MIT | Missing text |
| drm-sys | 0.8.1 | MIT | 23f18e03dc49df91 |
| equix | 0.8.2 | LGPL-3.0-only | Missing text |
| erased-serde | 0.4.12 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| futures-lite | 2.7.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91, 6226d0632e2e1a80 |
| gbm | 0.18.0 | MIT | 56ab09c42eb25164 |
| gbm-sys | 0.4.0 | MIT | 56ab09c42eb25164 |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | aaff376532ea30a0, 523a42c25d245dde |
| getset | 0.1.8 | MIT | 002c2696d92b5c8c |
| gl_generator | 0.14.0 | Apache-2.0 | cfc7749b96f63bd3 |
| h2 | 0.4.21 | MIT | b21623012e6c453d |
| hashlink | 0.12.3 | MIT OR Apache-2.0 | c144680885b29e47, e915669a595b11a2 |
| hermit-abi | 0.3.9 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| hickory-proto | 0.26.4 | MIT OR Apache-2.0 | 6b9522191b8cb712, dc470946f0a12750 |
| httpdate | 1.0.4 | MIT OR Apache-2.0 | 4d10fe5f3aa176b0, 934887691e05d69d |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | a9040321c3712d8f, 70c9d40f1f9545c3 |
| hyper | 1.13.1 | MIT | 2d01890414494742 |
| hyper-util | 0.1.22 | MIT | 9e0a97848ea543ae |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | a60eea8175145316, ecc269ef87fd38a1 |
| input | 0.9.1 | MIT | 56ab09c42eb25164 |
| input-sys | 1.19.0 | MIT | 56ab09c42eb25164 |
| inventory | 0.3.27 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| io-lifetimes | 1.0.11 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 495c30b45120f8af, a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| jiff | 1.1.1 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-core | 1.1.1 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-static | 0.2.46 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-static | 1.1.1 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-tzdb | 0.1.10 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-tzdb | 1.0.0 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-tzdb-platform | 1.0.0 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jni | 0.22.5 | MIT OR Apache-2.0 | Missing text |
| jni-macros | 0.22.5 | MIT OR Apache-2.0 | Missing text |
| jobserver | 0.1.36 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| keccak | 0.2.4 | Apache-2.0 OR MIT | a9040321c3712d8f, 8c7516d4b27b1e49 |
| khronos_api | 3.1.0 | Apache-2.0 | cfc7749b96f63bd3 |
| libc | 0.2.192 | MIT OR Apache-2.0 | 62c7a1e35f564068, 123a331b5dbf04c3 |
| libloading | 0.8.9 | ISC | b29f8b01452350c2 |
| liblzma-sys | 0.4.11 | MIT OR Apache-2.0 | a60eea8175145316, a90e2da47bdc152c |
| libseat | 0.2.4 | MIT | Missing text |
| libseat-sys | 0.2.0 | MIT | Missing text |
| libudev-sys | 0.1.4 | MIT | 871afd9d691846de |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 3290ae0fbc9ddb77, a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| linux-raw-sys | 0.9.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 3290ae0fbc9ddb77, a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| loom | 0.7.3 | MIT | 8ce0830173fdac60 |
| memchr | 2.8.4 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| mime | 0.3.18 | MIT OR Apache-2.0 | a60eea8175145316, df9cfd06d8a44d9a |
| mio | 1.2.6 | MIT | 07919255c7e04793 |
| nix | 0.32.0 | MIT | 66e3ee1fa7f909ad |
| openssl | 0.10.83 | Apache-2.0 | f3d4287b4a21c517, c6596eb7be8581c1 |
| openssl-macros | 0.1.2 | MIT OR Apache-2.0 | c6596eb7be8581c1, ea5ab440900ab271 |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| openssl-src | 400.1.0+4.1.0 | MIT/Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| openssl-sys | 0.9.119 | MIT | 378f5840b258e277 |
| os_pipe | 1.2.4 | MIT | 8f71659370c5268d |
| otlp-file-exporter | 0.2.2 | MIT OR Apache-2.0 | Missing text |
| pem | 4.0.1 | MIT | b7c76ff4466a3aeb |
| polling | 3.12.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| profiling | 1.0.18 | MIT OR Apache-2.0 | 10d30a673cd5e934, c8167fdeeed46d3f |
| profiling-procmacros | 1.0.18 | MIT OR Apache-2.0 | 10d30a673cd5e934, c8167fdeeed46d3f |
| prost | 0.14.6 | Apache-2.0 | a60eea8175145316 |
| prost-derive | 0.14.6 | Apache-2.0 | a60eea8175145316 |
| prost-types | 0.14.6 | Apache-2.0 | a60eea8175145316 |
| quick-xml | 0.41.0 | MIT | 5b2c207dcf571267 |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Missing text |
| rand | 0.10.5 | MIT OR Apache-2.0 | b45e2cf53cd85e1c, 35242e7a83f69875, 209fbbe0ad52d923 |
| rangemap | 1.10.0 | MIT/Apache-2.0 | 1c7745cc26c7294b, 29a4c3823ee29ee5 |
| rsqlite-vfs | 0.2.0 | MIT | Missing text |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 377c2e7c53250cc5, a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | a60eea8175145316, 7cfafc877eccc46c, 709e3175b4212f7b |
| schannel | 0.1.31 | MIT | 18f1de59396251e7 |
| serde | 1.0.230 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 | a60eea8175145316, 503558bfefe66ca1 |
| simd_cesu8 | 1.2.1 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| similar | 3.3.0 | Apache-2.0 | a60eea8175145316 |
| siphasher | 1.0.5 | MIT OR Apache-2.0 | c962ee4d1d05ddc1, cfc7749b96f63bd3, f9c4c77baa382800 |
| sketches-ddsketch | 0.3.2 | Apache-2.0 | 53e1575d9de48211 |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | a60eea8175145316, 0b28172679e0009b |
| smithay | 0.7.1 | MIT | 331891ba7afe9ea1 |
| socket2 | 0.6.7 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| sqlite-wasm-rs | 0.6.3 | MIT | e1c1975c3474cce3 |
| sync_wrapper | 1.0.3 | Apache-2.0 | 0d542e0c8804e39a |
| test-temp-dir | 0.9.2 | MIT OR Apache-2.0 | Missing text |
| tokio | 1.54.2 | MIT | 253cd04c6714889d |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| tonic | 0.14.11 | MIT | 5c686e0f7978412b |
| tonic-prost | 0.14.11 | MIT | Missing text |
| tor-cert-x509 | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-geoip | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-hsrproxy | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-hsservice | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-ptmgr | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-relay-crypto | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-rpc-connect | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-rpcbase | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tor-rtmock | 0.49.0 | MIT OR Apache-2.0 | Missing text |
| tracing | 0.1.45 | MIT | 898b1ae9821e98da |
| tracing-appender | 0.2.6 | MIT | 898b1ae9821e98da |
| tracing-attributes | 0.1.32 | MIT | 898b1ae9821e98da |
| tracing-core | 0.1.37 | MIT | 898b1ae9821e98da |
| tracing-subscriber | 0.3.24 | MIT | 898b1ae9821e98da |
| udev | 0.9.3 | MIT | 871afd9d691846de |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 | 23860c2a7b5d96b2, a60eea8175145316, 7b63ecd5f1902af1 |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-futures | 0.4.80 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wayland-backend | 0.3.17 | MIT | 1cb6f4dee8c649f1 |
| wayland-protocols | 0.32.13 | MIT | 1cb6f4dee8c649f1 |
| wayland-protocols-misc | 0.3.12 | MIT | 1cb6f4dee8c649f1 |
| wayland-protocols-wlr | 0.3.12 | MIT | 1cb6f4dee8c649f1 |
| wayland-scanner | 0.31.11 | MIT | 1cb6f4dee8c649f1 |
| wayland-server | 0.31.14 | MIT | 1cb6f4dee8c649f1 |
| wayland-sys | 0.31.11 | MIT | 1cb6f4dee8c649f1 |
| web-sys | 0.3.107 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| windows-link | 0.100.0 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-sys | 0.48.0 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-targets | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_aarch64_gnullvm | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_aarch64_msvc | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_gnu | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_msvc | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_gnu | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_gnullvm | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_msvc | 0.48.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| xkbcommon | 0.8.0 | MIT | aab1dc4d53ee52f6 |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | d4aca2f5936fa638, 875e64a5df9f892e, 319736510aa7dbd6 |
| xml-rs | 0.8.29 | MIT | 0dc18d924dc0a5f4 |
| xxhash-rust | 0.8.21 | BSL-1.0 | c9bff75738922193 |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 9d185ac6703c4b04, 83c1763356e822ad, 1a2f5c12ddc934d5 |
| zlib-rs | 0.6.10 | Zlib | e72111c52b7d96eb |

## Linux status controls

Linux links the OS copies of libasound and libdbus. The Rust bindings use
the MIT option. The C compiler helpers are build dependencies only.

| Crate | Version | Cargo license | Text IDs |
| --- | --- | --- | --- |
| alsa | 0.12.2 | Apache-2.0/MIT | 3cc33f8e76680b9c |
| alsa-sys | 0.6.1 | MIT | 219766b3420f49f6 |
| cc | 1.15.0 | MIT OR Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| dbus | 0.9.12 | Apache-2.0/MIT | de3911c2d98c8bd2 |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| libdbus-sys | 0.2.7 | Apache-2.0/MIT | de3911c2d98c8bd2 |

## Arti 2.9.0 companion and Shell workspace refresh

New versions selected by the ARMv7 and x86-64 Linux normal/build graphs
are listed below. Entries already inventoried at the same version are unchanged.

| Crate | Version | Cargo license | Text IDs |
| --- | --- | --- | --- |
| aes | 0.9.4 | MIT OR Apache-2.0 | 25f77efa393854f7, a9040321c3712d8f |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | 23f18e03dc49df91, 62c7a1e35f564068 |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | 4da95ec4ecb65b73, a60eea8175145316 |
| arti | 2.9.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| arti-client | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| async-compression | 0.4.54 | MIT OR Apache-2.0 | 88d1e3160df48926, a60eea8175145316 |
| bstr | 1.14.0 | MIT OR Apache-2.0 | 68653aaa727a2bfa, 6b7374c39a57e57f, a60eea8175145316 |
| byteorder | 1.5.1 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| bytes | 1.12.2 | MIT | 45f522cacecb1023 |
| caret | 0.11.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| cc | 1.12.0 | MIT OR Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| clap | 4.6.10 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| compression-codecs | 0.4.49 | MIT OR Apache-2.0 | 88d1e3160df48926, a60eea8175145316 |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | 73b9dc2e79c73089, a9040321c3712d8f |
| ctutils | 0.4.8 | Apache-2.0 OR MIT | 91585c36e4fb9ab4, cfc7749b96f63bd3 |
| curve25519-dalek | 5.1.0 | BSD-3-Clause | 9a4eec2812a40c48 |
| der | 0.8.3 | Apache-2.0 OR MIT | 73b9dc2e79c73089, a9040321c3712d8f |
| dirs | 7.0.0 | MIT OR Apache-2.0 | 6a2e0ade09a7d5f8, d3174ad63e721d4c |
| enumset | 1.1.15 | MIT/Apache-2.0 | a60eea8175145316, c87c7f72fd595c10 |
| enumset_derive | 0.15.1 | MIT/Apache-2.0 | a60eea8175145316, c87c7f72fd595c10 |
| errno | 0.3.15 | MIT OR Apache-2.0 | 8764a597675778dd, a60eea8175145316 |
| filetime | 0.2.30 | MIT/Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| find-msvc-tools | 0.1.16 | MIT OR Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| fs-mistrust | 0.16.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| fslock-guard | 0.9.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| futures-copy | 0.5.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| http | 1.6.0 | MIT OR Apache-2.0 | 8bb1b50b0e5c9399, dc91f8200e4b2a1f |
| inout | 0.2.6 | MIT OR Apache-2.0 | a07fcacc3c60de4d, a9040321c3712d8f |
| ipnet | 2.12.3 | MIT OR Apache-2.0 | 47dc9ff29128ddfb, 87d9feb9238c6bd8 |
| jiff | 0.2.46 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff | 1.1.0 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-core | 0.1.8 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-core | 1.1.0 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| libsqlite3-sys | 0.40.0 | MIT | c10c1f2733754647 |
| log | 0.4.35 | MIT OR Apache-2.0 | 6485b8ed310d3f03, a60eea8175145316 |
| mio | 1.2.5 | MIT | 07919255c7e04793 |
| notify | 8.2.2 | CC0-1.0 | e0456cbab4f7b5e7 |
| notify-types | 2.3.1 | MIT OR Apache-2.0 | b5b413d7421d728c, b63e167d61ced1d8 |
| oneshot-fused-workaround | 0.8.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| pin-project | 1.2.0 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| pin-project-internal | 1.2.0 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| rand | 0.10.4 | MIT OR Apache-2.0 | 209fbbe0ad52d923, 35242e7a83f69875, 90eb64f0279b0d94 |
| rangemap | 1.9.0 | MIT/Apache-2.0 | 1c7745cc26c7294b, 29a4c3823ee29ee5 |
| regex | 1.13.2 | MIT OR Apache-2.0 | 6485b8ed310d3f03, a60eea8175145316 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | 6485b8ed310d3f03, a60eea8175145316 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | 6485b8ed310d3f03, a60eea8175145316 |
| retry-error | 0.14.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| rusqlite | 0.42.0 | MIT | c10c1f2733754647 |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 23f18e03dc49df91, 268872b9816f90fd, 377c2e7c53250cc5, a60eea8175145316 |
| rustls | 0.23.47 | Apache-2.0 OR ISC OR MIT | 709e3175b4212f7b, 7cfafc877eccc46c, a60eea8175145316 |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | 45fd05c4865e7c35, 9117d922e6671255 |
| rustls-webpki | 0.103.17 | ISC | 5b698ca13897be3a |
| safelog | 0.10.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| sdl2 | 0.39.0 | MIT | df7af208e28b219a |
| sdl2-sys | 0.39.0 | MIT AND Zlib | 97f35b302b361680, df7af208e28b219a |
| secmem-proc | 0.3.9 | MIT OR Apache-2.0 | 0a991983affbf137, 4d10fe5f3aa176b0, 6827f279c9fc79c3 |
| serde_with | 3.25.0 | MIT OR Apache-2.0 | 7576269ea71f767b, a60eea8175145316 |
| serde_with_macros | 3.25.0 | MIT OR Apache-2.0 | 7576269ea71f767b, a60eea8175145316 |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | 831e0f43ad0bf014, a9040321c3712d8f |
| slotmap-careful | 0.9.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | 0b28172679e0009b, a60eea8175145316 |
| toml_edit | 0.25.21+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| tor-async-utils | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-basic-utils | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-bin-common | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-bytes | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cell | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cert | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-chanmgr | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-checkable | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-circmgr | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-path | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-shared | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-consdiff | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirclient | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dircommon | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirmgr | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-error | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-general-addr | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-guardmgr | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hsclient | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hscrypto | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-key-forge | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-keymgr | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-linkspec | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-llcrypto | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-log-ratelim | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota-cost | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdir | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdoc | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-persist | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-proto | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-protover | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-relay-selection | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rtcompat | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-socksproto | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-units | 0.49.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | 3fa4ca83dcc92378, c30152c94a6d75e0, cfc7749b96f63bd3 |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | 3210be7332b5bdf4, 3fa4ca83dcc92378, cfc7749b96f63bd3 |
| walkdir | 2.5.1 | Unlicense/MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 1a2f5c12ddc934d5, 83c1763356e822ad, 9d185ac6703c4b04 |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | 8c7516d4b27b1e49, cfc7749b96f63bd3 |
| zstd | 0.14.5 | BSD-3-Clause | ce4868c8e4ebe47a |
| zstd-safe | 8.4.0 | BSD-3-Clause | ce4868c8e4ebe47a |

## Arti 2.7.0 bridge lock updates

The 1.0.5 release uses the publisher's genuine 2.7.0 source. Unchanged
dependencies retain their existing notices below. These are the new lock
entries relative to the publisher's 2.7.0 lock. Collected source texts and hashes
are in the [verbatim notices](../THIRD_PARTY_LICENSES.txt).

| Crate | Version | Cargo license | Text IDs |
| --- | --- | --- | --- |
| ctutils | 0.4.6 | Apache-2.0 OR MIT | cfc7749b96f63bd3, 91585c36e4fb9ab4 |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | a60eea8175145316, 20c7855c364d57ea |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | a60eea8175145316, 7cfafc877eccc46c, 709e3175b4212f7b |
| rustls-webpki | 0.103.16 | ISC | 5b698ca13897be3a |
| url | 2.5.9 | MIT OR Apache-2.0 | a60eea8175145316, b38f11f6096706e6 |
| zstd | 0.13.4 | BSD-3-Clause | ce4868c8e4ebe47a |
| zstd-safe | 7.4.2 | BSD-3-Clause | ce4868c8e4ebe47a |
| zstd-sys | 2.2.0+zstd.1.6.0 | BSD-3-Clause AND BSD-2-Clause | ce4868c8e4ebe47a, 982cd76c8a6b5c59, bf7017a73a95ea63, 7055266497633c90, f9c375a1be4a41f7 |

## Rust 1.100.1 workspace and Arti 2.8.0 refresh

The 2026-11-27 review checked the workspace lock and the complete upstream
Arti 2.8.0 lock. The table adds rows for new versions. Existing rows below also
apply where their versions recur. All 51 workspace registry entries and the
selected Arti normal/build graphs for ARMv7 (423 packages), AArch64 (423) and
x86-64 (424) have notice references. `MISSING` in the new rows applies to entries
outside those graphs.

| Crate | Version | Declared terms | Text IDs |
| --- | --- | --- | --- |
| android_system_properties | 0.1.6 | MIT OR Apache-2.0 | 216486f29671a426, 80f275e90d799911 |
| arbitrary | 1.5.0 | MIT OR Apache-2.0 | a60eea8175145316, 15656cc11a8331f2 |
| arti | 2.8.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| arti-client | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| arti-rpcserver | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| assert_cmd | 2.2.2 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| async-compression | 0.4.51 | MIT OR Apache-2.0 | a60eea8175145316, 88d1e3160df48926 |
| async-ctrlc | 1.2.0 | MIT OR Apache-2.0 | cfc7749b96f63bd3, 7afad75f09707cb8 |
| async-executor | 1.14.1 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-fs | 2.2.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| aws-lc-rs | 1.18.2 | ISC AND (Apache-2.0 OR ISC) | b50b376e7d24a059 |
| aws-lc-sys | 0.46.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | 728536b4160e051f, 977c541bd25ffe36 |
| base16ct | 1.0.0 | Apache-2.0 OR MIT | a9040321c3712d8f, 54fb6dfe99a6906f |
| base64 | 0.23.1 | MIT OR Apache-2.0 | a60eea8175145316, ab499c75a0f0da8e |
| bincode | 1.3.3 | MIT | 237710d4c9dd8eb7 |
| blake2 | 0.11.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 3721e5764ca38405 |
| blocking | 1.7.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| caret | 0.11.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| cc | 1.9.0 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| clap | 4.6.7 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| clap_builder | 4.6.7 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| clap_derive | 4.6.7 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| clap_lex | 1.1.1 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| coarsetime | 0.1.38 | BSD-2-Clause | cf558435a690bea8 |
| combine | 4.6.9 | MIT | 9bbc1b3dc4674a9e |
| compression-codecs | 0.4.46 | MIT OR Apache-2.0 | a60eea8175145316, 88d1e3160df48926 |
| compression-core | 0.4.34 | MIT OR Apache-2.0 | a60eea8175145316, 88d1e3160df48926 |
| console-api | 0.9.0 | MIT | d4ecf952201c14fd |
| console-subscriber | 0.5.0 | MIT | d4ecf952201c14fd |
| const-hex | 1.19.3 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| content_inspector | 0.2.4 | MIT/Apache-2.0 | c71d239df91726fc, f9c4c77baa382800 |
| core_detect | 1.0.0 | MIT/Apache-2.0 | 769f80b5bcb42ed0, 8569ebf6bf52937b |
| crc32fast | 1.5.3 | MIT OR Apache-2.0 | c6596eb7be8581c1, 61d383b05b87d78f |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | c6596eb7be8581c1, 61d383b05b87d78f |
| critical-section | 1.2.0 | MIT OR Apache-2.0 | a60eea8175145316, fee6bdac4b917351 |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6, b16db96b93b1d7cf |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6 |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6 |
| crossbeam-queue | 0.3.14 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6 |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6 |
| ctutils | 0.4.6 | Apache-2.0 OR MIT | cfc7749b96f63bd3, 91585c36e4fb9ab4 |
| curve25519-dalek | 5.0.0 | BSD-3-Clause | 403c53069750101a |
| darling | 0.24.1 | MIT | 8ea93490d74a5a1b |
| darling_core | 0.24.1 | MIT | 8ea93490d74a5a1b |
| darling_macro | 0.24.1 | MIT | 8ea93490d74a5a1b |
| defmt | 1.2.0 | MIT OR Apache-2.0 | 8173d5c29b4f956d, 2710a622a896bba6 |
| defmt-macros | 1.2.0 | MIT OR Apache-2.0 | 8173d5c29b4f956d, 2710a622a896bba6 |
| defmt-parser | 1.1.0 | MIT OR Apache-2.0 | 8173d5c29b4f956d, 2710a622a896bba6 |
| der | 0.8.2 | Apache-2.0 OR MIT | a9040321c3712d8f, 73b9dc2e79c73089 |
| deranged | 0.5.9 | MIT OR Apache-2.0 | edd65bdd88957a20, 231c837c45eb53f1 |
| derive-deftly | 1.14.0 | MIT | 8ca14a71ccb997fc |
| derive-deftly-macros | 1.14.0 | MIT | 8ca14a71ccb997fc |
| derive_arbitrary | 1.5.0 | MIT OR Apache-2.0 | a60eea8175145316, 15656cc11a8331f2 |
| difflib | 0.4.0 | MIT | MISSING |
| ed25519 | 3.0.0 | Apache-2.0 OR MIT | 78779d420019e6b4, 9aa4f92bfcde293e |
| ed25519-dalek | 3.0.0 | BSD-3-Clause | 7a313964a6e05079 |
| either | 1.19.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| enum-map | 2.7.3 | MIT OR Apache-2.0 | MISSING |
| enum-map-derive | 0.17.0 | MIT OR Apache-2.0 | MISSING |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | a60eea8175145316, 7365cc8878a1d7ce |
| equix | 0.8.1 | LGPL-3.0-only | e40081d18f17b678 |
| evmap | 11.0.0 | MIT OR Apache-2.0 | a60eea8175145316, f7fe9b76fcfa0542 |
| fiat-crypto | 0.3.0 | MIT OR Apache-2.0 OR BSD-1-Clause | 6c935d087a2992d0, 9eacbcb81be66084, 0c1240e29b4a2c52, 0034712d5e97a4f5 |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | a60eea8175145316, 025436edff4cfcdd |
| foreign-types | 0.3.2 | MIT/Apache-2.0 | c6596eb7be8581c1, 333ea3aaa3cadb81 |
| foreign-types-shared | 0.1.1 | MIT/Apache-2.0 | c6596eb7be8581c1, 333ea3aaa3cadb81 |
| fs-mistrust | 0.16.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| fslock-guard | 0.9.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| futures-copy | 0.5.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| generator | 0.8.11 | MIT/Apache-2.0 | 7ecb6108c3b85703, d0efb39501d05934 |
| glob | 0.3.4 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| gloo-timers | 0.3.0 | MIT OR Apache-2.0 | MISSING |
| h2 | 0.4.20 | MIT | b21623012e6c453d |
| hashbag | 0.1.13 | MIT OR Apache-2.0 | be0118a3cb526bf5, 718304891df596a5 |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | a60eea8175145316, ff8f68cb076caf8c |
| hashlink | 0.12.2 | MIT OR Apache-2.0 | c144680885b29e47, e915669a595b11a2 |
| hashx | 0.10.1 | LGPL-3.0-only | e40081d18f17b678 |
| hdrhistogram | 7.6.0 | MIT/Apache-2.0 | a60eea8175145316, 697f5ef68facecab |
| hermit-abi | 0.5.3 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| hickory-proto | 0.26.3 | MIT OR Apache-2.0 | 6b9522191b8cb712, dc470946f0a12750 |
| hkdf | 0.13.0 | MIT OR Apache-2.0 | 59013a5c8d3a19c2, d288f9c9b4590446 |
| hmac | 0.13.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 9e0dfd2dd4173a53 |
| http-body-util | 0.1.5 | MIT | 248378d0a3383c17 |
| hyper | 1.12.0 | MIT | 2d01890414494742 |
| hyper-timeout | 0.5.2 | MIT OR Apache-2.0 | a60eea8175145316, cc87cc2020d8b172 |
| hyper-util | 0.1.21 | MIT | 9e0a97848ea543ae |
| icu_collections | 2.4.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_locale_core | 2.4.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_normalizer | 2.4.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_properties | 2.4.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_properties_data | 2.4.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_provider | 2.4.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| inout | 0.2.5 | MIT OR Apache-2.0 | a9040321c3712d8f, a07fcacc3c60de4d |
| inventory | 0.3.25 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| ipnet | 2.12.2 | MIT OR Apache-2.0 | 87d9feb9238c6bd8, 47dc9ff29128ddfb |
| itertools | 0.13.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| itoa | 1.0.19 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| jiff | 0.2.38 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-core | 0.1.1 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-static | 0.2.38 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-tzdb | 0.1.9 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| jiff-tzdb-platform | 0.1.3 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| js-sys | 0.3.106 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| k12 | 0.5.1 | Apache-2.0 OR MIT | a9040321c3712d8f, 73b9dc2e79c73089 |
| kqueue | 1.2.1 | MIT | 9dc7535841863372 |
| left-right | 0.11.8 | MIT OR Apache-2.0 | a60eea8175145316, f7fe9b76fcfa0542 |
| libc | 0.2.191 | MIT OR Apache-2.0 | 62c7a1e35f564068, 123a331b5dbf04c3 |
| liblzma | 0.4.9 | MIT OR Apache-2.0 | a60eea8175145316, a90e2da47bdc152c |
| liblzma-sys | 0.4.9 | MIT OR Apache-2.0 | a60eea8175145316, a90e2da47bdc152c, 616a3ad264ce29b8, 0b01625d853911cd, edaef632cbb643e4, 3972dc9744f6499f, 20e50fe7aae3e563 |
| libredox | 0.1.25 | MIT | 8d073a6a80d1ef2d |
| libsqlite3-sys | 0.38.2 | MIT | c10c1f2733754647, ea4fcb309f14a220 |
| loom | 0.7.2 | MIT | 8ce0830173fdac60 |
| maybenot | 2.2.2 | MIT OR Apache-2.0 | MISSING |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | 04ea4849dba9dcae, 0d25d03b5ab49576 |
| metrics-exporter-prometheus | 0.18.3 | MIT AND Apache-2.0 | efab6bad93b11c2a |
| metrics-util | 0.20.4 | MIT | efab6bad93b11c2a |
| mio | 1.2.4 | MIT | 07919255c7e04793 |
| nom | 8.0.0 | MIT | 4dbda04344456f09 |
| normalize-line-endings | 0.3.0 | Apache-2.0 | b40930bbcf80744c |
| objc2 | 0.6.5 | MIT | MISSING |
| oneshot-fused-workaround | 0.8.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| openssl | 0.10.81 | Apache-2.0 | f3d4287b4a21c517, c6596eb7be8581c1 |
| openssl-macros | 0.1.1 | MIT/Apache-2.0 | c6596eb7be8581c1, ea5ab440900ab271 |
| openssl-src | 300.6.1+3.6.3 | MIT/Apache-2.0 | a60eea8175145316, 378f5840b258e277, 7d5450cb2d142651 |
| openssl-sys | 0.9.117 | MIT | 378f5840b258e277 |
| opentelemetry | 0.33.1 | Apache-2.0 | MISSING |
| opentelemetry-http | 0.33.1 | Apache-2.0 | MISSING |
| opentelemetry-otlp | 0.33.1 | Apache-2.0 | MISSING |
| opentelemetry-proto | 0.33.1 | Apache-2.0 | MISSING |
| opentelemetry_sdk | 0.33.1 | Apache-2.0 | MISSING |
| os_pipe | 1.2.3 | MIT | 8f71659370c5268d |
| otlp-file-exporter | 0.2.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| pem | 4.0.0 | MIT | b7c76ff4466a3aeb |
| pin-utils | 0.1.1 | MIT OR Apache-2.0 | a4db788775cb25f2, 28802412d2bfbafe |
| pkcs8 | 0.11.0 | Apache-2.0 OR MIT | a9040321c3712d8f, 73b9dc2e79c73089 |
| portable-atomic | 1.15.0 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| portable-atomic-util | 0.2.8 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | 155420c6403d4e0f, 070dbc7dda03a292 |
| predicates | 3.1.4 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| predicates-core | 1.0.10 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| predicates-tree | 1.0.13 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| proc-macro-error-attr3 | 3.1.1 | MIT OR Apache-2.0 | 6fd0f3522047150c, 544b3aed1fd723d0 |
| proc-macro-error3 | 3.1.1 | MIT OR Apache-2.0 | 8cdfc2c3fe15f6bd, 4d6bf8cef395998b |
| proptest | 1.12.0 | MIT OR Apache-2.0 | a60eea8175145316, d8e0806926ce9f0a |
| prost | 0.14.4 | Apache-2.0 | a60eea8175145316 |
| prost-derive | 0.14.4 | Apache-2.0 | a60eea8175145316 |
| prost-types | 0.14.4 | Apache-2.0 | a60eea8175145316 |
| quanta | 0.12.6 | MIT | 7bdd587c9ff64c56 |
| rand | 0.10.3 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rand_distr | 0.5.1 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 6df43f6f4b5d4587, a771e4354f6b3ad4 |
| rand_xorshift | 0.5.0 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rand_xoshiro | 0.7.0 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 62c7a1e35f564068, 31edd94ac8450527 |
| rapidhash | 4.5.1 | MIT OR Apache-2.0 | d902d7d4433c0809, d7bb236e93b1117d |
| raw-cpuid | 11.6.0 | MIT | cdd45f4d0c552c3a |
| rayon | 1.12.0 | MIT OR Apache-2.0 | a60eea8175145316, 0621878e61f0d0fd |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | a60eea8175145316, 0621878e61f0d0fd |
| redox_users | 0.5.3 | MIT | e6a8ae2d79608378 |
| ref-cast | 1.0.27 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| ref-cast-impl | 1.0.27 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| reqwest | 0.13.5 | MIT OR Apache-2.0 | 751963a8b88c0e3a, dd87e27dfbaa888c |
| retry-error | 0.14.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| rusqlite | 0.40.2 | MIT | c10c1f2733754647 |
| rustix | 1.1.5 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 377c2e7c53250cc5, a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | a60eea8175145316, 7cfafc877eccc46c, 709e3175b4212f7b |
| rustls-webpki | 0.103.16 | ISC | 5b698ca13897be3a |
| safelog | 0.10.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| saturating-time | 0.6.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| schannel | 0.1.30 | MIT | aa72991ac35b4de0 |
| schemars | 1.2.3 | MIT | 1954992a2b32e8a2 |
| sdl2 | 0.38.1 | MIT | df7af208e28b219a |
| sdl2-sys | 0.38.1 | MIT AND Zlib | df7af208e28b219a, 9928507f684c1965 |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_spanned | 1.1.2 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| serde_with | 3.24.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| serde_with_macros | 3.24.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| sha1 | 0.11.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 831e0f43ad0bf014 |
| sha2 | 0.11.1 | MIT OR Apache-2.0 | a9040321c3712d8f, 831e0f43ad0bf014 |
| sha2 | 0.11.2 | MIT OR Apache-2.0 | a9040321c3712d8f, 831e0f43ad0bf014 |
| sha256 | 1.6.0 | MIT OR Apache-2.0 | 6abdf02d42aac209, 3b6285c9fd80ee3e |
| shake | 0.1.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 083cb05a34eb9c78 |
| shlex | 1.3.0 | MIT OR Apache-2.0 | 553fffcd9b1cb158, 4455bf75a9115410 |
| signature | 3.0.0 | Apache-2.0 OR MIT | a9040321c3712d8f, 9aa4f92bfcde293e |
| similar | 3.2.0 | Apache-2.0 | a60eea8175145316 |
| siphasher | 1.0.4 | MIT OR Apache-2.0 | c962ee4d1d05ddc1, cfc7749b96f63bd3, f9c4c77baa382800 |
| sketches-ddsketch | 0.3.1 | Apache-2.0 | 53e1575d9de48211 |
| slotmap-careful | 0.9.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| smallvec | 1.16.3 | MIT OR Apache-2.0 | a60eea8175145316, 0b28172679e0009b |
| smol | 2.0.2 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| snapbox | 1.2.2 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| snapbox-macros | 1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| spki | 0.8.1 | Apache-2.0 OR MIT | a9040321c3712d8f, 57a4d75c1d095bb9 |
| strobe-rs | 0.13.0 | MIT/Apache-2.0 | 2b95a15b53061b79, b443b02900b5839e |
| syn | 3.0.10 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| syn | 3.0.9 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| synstructure | 0.14.0 | MIT | 219920e865eee70b |
| syslog-tracing | 0.3.1 | MIT | 23f18e03dc49df91 |
| termtree | 0.5.1 | MIT | 6efb0476a1cc0850 |
| test-temp-dir | 0.9.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| tiny-keccak | 2.0.2 | CC0-1.0 | a2010f343487d3f7 |
| tinystr | 0.8.5 | Unicode-3.0 | f367c1b8e1aa2624 |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | cfc7749b96f63bd3, fd80a26fbb3f644a, 84b34dd7608f7fb9 |
| tokio | 1.54.1 | MIT | 253cd04c6714889d |
| tokio-stream | 0.1.19 | MIT | 253cd04c6714889d |
| tokio-util | 0.7.20 | MIT | 253cd04c6714889d |
| toml | 1.1.8+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml_datetime | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml_edit | 0.25.17+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml_parser | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml_writer | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | 249fdb6694467dd6, 6efb0476a1cc0850 |
| tonic | 0.14.6 | MIT | e24a56698aa6feaf |
| tonic-prost | 0.14.6 | MIT | MISSING |
| tor-async-utils | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-basic-utils | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-bin-common | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-bytes | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cell | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cert | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cert-x509 | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-chanmgr | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-checkable | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-circmgr | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-path | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-shared | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-consdiff | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirclient | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dircommon | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirmgr | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-error | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-general-addr | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-geoip | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-geoip-db | 0.1.1 | MIT OR Apache-2.0 | MISSING |
| tor-guardmgr | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hsclient | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hscrypto | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hsrproxy | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hsservice | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-key-forge | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-keymgr | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-linkspec | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-llcrypto | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-log-ratelim | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota-cost | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdir | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdoc | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-persist | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-proto | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-protover | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-ptmgr | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-relay-crypto | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-relay-selection | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rpc-connect | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rpcbase | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rtcompat | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rtmock | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-socksproto | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-units | 0.48.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tracing-journald | 0.3.2 | MIT | 898b1ae9821e98da |
| tracing-opentelemetry | 0.34.0 | MIT | 898b1ae9821e98da |
| trycmd | 1.2.1 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| typetag | 0.2.23 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| typetag-impl | 0.2.23 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| unarray | 0.1.4 | MIT OR Apache-2.0 | c71d239df91726fc, 002c2696d92b5c8c |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | 62c7a1e35f564068, 23f18e03dc49df91, f7db81051789b729 |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | 23860c2a7b5d96b2, a60eea8175145316, 7b63ecd5f1902af1 |
| value-bag | 1.14.1 | Apache-2.0 OR MIT | a60eea8175145316, 5d1bf69a3993489f |
| vt100 | 0.18.1 | MIT | 53a04b0a11073f3d |
| wait-timeout | 0.2.1 | MIT/Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| want | 0.3.2 | MIT | a65f5d0a945d2677 |
| wasm-bindgen | 0.2.129 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-futures | 0.4.79 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-macro | 0.2.129 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-macro-support | 0.2.129 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-shared | 0.2.129 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| web-sys | 0.3.106 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| web-time-compat | 0.3.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| winnow | 1.0.5 | MIT | cb5aedb296c5246d |
| x25519-dalek | 3.0.0 | BSD-3-Clause | bebc725b8cb1ba1e |
| xxhash-rust | 0.8.19 | BSL-1.0 | c9bff75738922193 |
| yoke | 0.8.4 | Unicode-3.0 | f367c1b8e1aa2624 |
| yoke-derive | 0.8.4 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerocopy | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | 9d185ac6703c4b04, 83c1763356e822ad, 1a2f5c12ddc934d5 |
| zerocopy-derive | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | 9d185ac6703c4b04, 83c1763356e822ad, 1a2f5c12ddc934d5 |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | f367c1b8e1aa2624 |
| zeroize | 1.9.1 | Apache-2.0 OR MIT | cfc7749b96f63bd3, 8c7516d4b27b1e49 |
| zerovec | 0.11.9 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerovec-derive | 0.11.7 | Unicode-3.0 | f367c1b8e1aa2624 |
| zlib-rs | 0.6.9 | Zlib | e72111c52b7d96eb |
| zstd | 0.14.3 | BSD-3-Clause | ce4868c8e4ebe47a |
| zstd-safe | 8.2.0 | BSD-3-Clause | ce4868c8e4ebe47a |
| zstd-sys | 2.1.2+zstd.1.5.7 | BSD-3-Clause | ce4868c8e4ebe47a, bf7017a73a95ea63, f9c375a1be4a41f7, 7055266497633c90 |

## Existing inventory

The 2026-10-04 review covered Arti 2.7.0's selected ARMv7 normal/build graph and
upstream lockfile, retaining historical 2.6.0 rows. The 1.0.3 refresh added or
updated 106 graph rows and verified Tor and derive-deftly MIT texts at their
registry VCS revisions.

| Crate | Version | Declared terms | Text IDs |
| --- | --- | --- | --- |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | 861399f8c21c042b, 8ada45cd9f843acf, 23f18e03dc49df91 |
| aes | 0.9.2 | MIT OR Apache-2.0 | a9040321c3712d8f, 25f77efa393854f7 |
| aes | 0.9.3 | MIT OR Apache-2.0 | 25f77efa393854f7, a9040321c3712d8f |
| aho-corasick | 1.1.5 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| amplify | 4.9.0 | MIT | b657a3cfbfc77ab8 |
| amplify_derive | 4.0.1 | Apache-2.0 | a7173d3ff287d45c |
| amplify_num | 0.5.4 | Apache-2.0 | a6cba85bc92e0cff |
| amplify_syn | 2.0.1 | Apache-2.0 | a7173d3ff287d45c |
| android_system_properties | 0.1.5 | MIT/Apache-2.0 | 216486f29671a426, 80f275e90d799911 |
| anstream | 1.0.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anstyle | 1.0.14 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anstyle-parse | 1.0.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anstyle-query | 1.1.5 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anstyle-wincon | 3.0.11 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| anyhow | 1.0.104 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| arbitrary | 1.4.2 | MIT OR Apache-2.0 | a60eea8175145316, 15656cc11a8331f2 |
| arrayvec | 0.7.8 | MIT OR Apache-2.0 | a60eea8175145316, 4da95ec4ecb65b73 |
| arti | 2.6.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| arti | 2.7.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| arti-client | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| arti-client | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| ascii | 1.1.0 | Apache-2.0 OR MIT | fabba0cb7d00a4b3, 7e4b8a17b118d3d7 |
| asn1-rs | 0.7.2 | MIT OR Apache-2.0 | a60eea8175145316, a5c61b93b6ee1d10 |
| asn1-rs-derive | 0.6.0 | MIT OR Apache-2.0 | a60eea8175145316, a5c61b93b6ee1d10 |
| asn1-rs-impl | 0.2.0 | MIT/Apache-2.0 | a5c61b93b6ee1d10 |
| assert_matches | 1.5.0 | MIT/Apache-2.0 | a60eea8175145316, d4c1ce21c702ac8f |
| async-channel | 1.9.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-compression | 0.4.43 | MIT OR Apache-2.0 | a60eea8175145316, 88d1e3160df48926 |
| async-executor | 1.14.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-global-executor | 2.4.1 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-io | 2.6.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-lock | 3.4.2 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-native-tls | 0.6.0 | MIT/Apache-2.0 | f9ed63273aacf8a9, 23f18e03dc49df91 |
| async-net | 2.0.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-process | 2.5.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-signal | 0.2.14 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-std | 1.13.2 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-task | 4.7.1 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| async-trait | 0.1.91 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | 23f18e03dc49df91, 62c7a1e35f564068 |
| async_executors | 0.7.0 | Unlicense | 88d9b4eb60579c19 |
| asynchronous-codec | 0.7.0 | MIT | c0d9430a95a7361e |
| atomic | 0.5.3 | Apache-2.0/MIT | a60eea8175145316, c9a75f18b9ab2927 |
| atomic | 0.6.1 | Apache-2.0/MIT | a60eea8175145316, c9a75f18b9ab2927 |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91, 6226d0632e2e1a80 |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | a60eea8175145316, 27995d58ad5c1145 |
| axum | 0.8.9 | MIT | 6a13bc24a100a681 |
| axum-core | 0.5.6 | MIT | 008c87afcd2e626e |
| base16ct | 0.2.0 | Apache-2.0 OR MIT | a9040321c3712d8f, 0aa8963e105e8b6e |
| base64 | 0.22.1 | MIT OR Apache-2.0 | a60eea8175145316, 0dd882e53de11566 |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | a9040321c3712d8f, 2d1c57bff28344b9 |
| bincode | 2.0.1 | MIT | 90d7e062634054e6 |
| bitflags | 1.3.2 | MIT/Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| bitflags | 2.13.1 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| bitvec | 1.1.1 | MIT | 411781fd38700f23 |
| blake2 | 0.10.6 | MIT OR Apache-2.0 | a9040321c3712d8f, 9c768944eb4a0422 |
| blanket | 0.3.0 | MIT | 8cfbc6fbb2b3a27d |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | a9040321c3712d8f, d5c22aa3118d240e |
| block-buffer | 0.12.1 | MIT OR Apache-2.0 | a9040321c3712d8f, 98181e7249d0c017 |
| block2 | 0.6.2 | MIT | MISSING |
| blocking | 1.6.2 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| bs58 | 0.5.1 | MIT/Apache-2.0 | a60eea8175145316, 42d3bf7e7d4d49d7 |
| bstr | 1.13.0 | MIT OR Apache-2.0 | 68653aaa727a2bfa, a60eea8175145316, 6b7374c39a57e57f |
| bstr | 1.13.1 | MIT OR Apache-2.0 | 68653aaa727a2bfa, 6b7374c39a57e57f, a60eea8175145316 |
| bumpalo | 3.20.3 | MIT OR Apache-2.0 | a60eea8175145316, 65f94e99ddaf4f5d |
| by_address | 1.2.1 | MIT OR Apache-2.0 | a60eea8175145316, daa94322de7eab88 |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | e3ba223bb1423f0a, 9df9ba60a11af705, 84b34dd7608f7fb9 |
| byteorder | 1.5.0 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| bytes | 1.12.1 | MIT | 45f522cacecb1023 |
| caret | 0.10.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| caret | 0.11.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| cc | 1.4.0 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| cc | 1.4.4 | MIT OR Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| cfg_aliases | 0.2.2 | MIT | 31b94860253d8ec7, 1e2b7ade3fb22813 |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | a9040321c3712d8f, b8c6939380a400f5 |
| chrono | 0.4.45 | MIT OR Apache-2.0 | 946c9835d8034d24 |
| cipher | 0.4.4 | MIT OR Apache-2.0 | a9040321c3712d8f, 5c7bd92d1f096f12 |
| cipher | 0.5.2 | MIT OR Apache-2.0 | a9040321c3712d8f, 950d712c518a02fc |
| clap | 4.6.5 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| clap | 4.6.6 | MIT OR Apache-2.0 | 6efb0476a1cc0850, c6596eb7be8581c1 |
| clap_builder | 4.6.5 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| clap_builder | 4.6.6 | MIT OR Apache-2.0 | 6efb0476a1cc0850, c6596eb7be8581c1 |
| clap_derive | 4.6.4 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| clap_lex | 1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| cmake | 0.1.58 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| cmov | 0.5.4 | Apache-2.0 OR MIT | cfc7749b96f63bd3, 70c9d40f1f9545c3 |
| coarsetime | 0.1.37 | BSD-2-Clause | cf558435a690bea8 |
| colorchoice | 1.0.5 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| combine | 4.6.7 | MIT | 9bbc1b3dc4674a9e |
| compression-codecs | 0.4.38 | MIT OR Apache-2.0 | a60eea8175145316, 88d1e3160df48926 |
| compression-core | 0.4.32 | MIT OR Apache-2.0 | a60eea8175145316, 88d1e3160df48926 |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| const-oid | 0.10.2 | Apache-2.0 OR MIT | a9040321c3712d8f, 73b9dc2e79c73089 |
| const-oid | 0.9.6 | Apache-2.0 OR MIT | a9040321c3712d8f, bada9e7ed8dc00d6 |
| convert_case | 0.10.0 | MIT | aed7b1758e35afa0 |
| cookie-factory | 0.3.3 | MIT | d09216dc1ea5f273 |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | a60eea8175145316, 62065228e42caebc |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | a60eea8175145316, 62065228e42caebc |
| cpubits | 0.1.1 | MIT OR Apache-2.0 | a9040321c3712d8f, 003736bc98408b53 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | a9040321c3712d8f, ae9baa7beea91027 |
| cpufeatures | 0.3.0 | MIT OR Apache-2.0 | a9040321c3712d8f, ae9baa7beea91027 |
| cpufeatures | 0.3.1 | MIT OR Apache-2.0 | 73b9dc2e79c73089, a9040321c3712d8f |
| crc32fast | 1.5.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 61d383b05b87d78f |
| crc32fast | 1.5.1 | MIT OR Apache-2.0 | 61d383b05b87d78f, c6596eb7be8581c1 |
| crc32fast | 1.5.2 | MIT OR Apache-2.0 | c6596eb7be8581c1, 61d383b05b87d78f |
| crossbeam-channel | 0.5.16 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6, b16db96b93b1d7cf |
| crossbeam-queue | 0.3.13 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6 |
| crossbeam-utils | 0.8.22 | MIT OR Apache-2.0 | a60eea8175145316, 5734ed989dfca1f6 |
| crunchy | 0.2.4 | MIT | 3eab77734a181b2a |
| crypto-bigint | 0.5.5 | Apache-2.0 OR MIT | a9040321c3712d8f, 90c503b61dee04e1 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | a9040321c3712d8f, 3521672491a34794 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | a9040321c3712d8f, d2e7ec5355c96eea |
| ctr | 0.10.1 | MIT OR Apache-2.0 | a9040321c3712d8f, 63af4bea227c94d0 |
| ctrlc | 3.5.2 | MIT/Apache-2.0 | 3481c338b8e2760b, 23f18e03dc49df91 |
| ctutils | 0.4.2 | Apache-2.0 OR MIT | cfc7749b96f63bd3, 91585c36e4fb9ab4 |
| curve25519-dalek | 4.1.3 | BSD-3-Clause | cca0bd3c4fcdba74 |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| darling | 0.14.4 | MIT | 8ea93490d74a5a1b |
| darling | 0.21.3 | MIT | 8ea93490d74a5a1b |
| darling | 0.23.0 | MIT | 8ea93490d74a5a1b |
| darling_core | 0.14.4 | MIT | 8ea93490d74a5a1b |
| darling_core | 0.21.3 | MIT | 8ea93490d74a5a1b |
| darling_core | 0.23.0 | MIT | 8ea93490d74a5a1b |
| darling_macro | 0.14.4 | MIT | 8ea93490d74a5a1b |
| darling_macro | 0.21.3 | MIT | 8ea93490d74a5a1b |
| darling_macro | 0.23.0 | MIT | 8ea93490d74a5a1b |
| data-encoding | 2.11.1 | MIT | b68ad1a3367b8254 |
| der | 0.7.10 | Apache-2.0 OR MIT | a9040321c3712d8f, ad64fcb9589f1627 |
| der-parser | 10.0.0 | MIT OR Apache-2.0 | a60eea8175145316, a5c61b93b6ee1d10 |
| der_derive | 0.7.3 | Apache-2.0 OR MIT | a9040321c3712d8f, bada9e7ed8dc00d6 |
| deranged | 0.5.8 | MIT OR Apache-2.0 | edd65bdd88957a20, 231c837c45eb53f1 |
| derive-deftly | 1.11.5 | MIT | 8ca14a71ccb997fc |
| derive-deftly | 1.12.0 | MIT | 8ca14a71ccb997fc |
| derive-deftly-macros | 1.11.5 | MIT | 8ca14a71ccb997fc |
| derive-deftly-macros | 1.12.0 | MIT | 8ca14a71ccb997fc |
| derive_arbitrary | 1.4.2 | MIT OR Apache-2.0 | a60eea8175145316, 15656cc11a8331f2 |
| derive_builder_core_fork_arti | 0.11.2 | MIT/Apache-2.0 | c6596eb7be8581c1, 8c9612877aacfa1b |
| derive_builder_fork_arti | 0.11.2 | MIT/Apache-2.0 | c6596eb7be8581c1, 8c9612877aacfa1b |
| derive_builder_macro_fork_arti | 0.11.2 | MIT/Apache-2.0 | c6596eb7be8581c1, 8c9612877aacfa1b |
| derive_more | 2.1.1 | MIT | 8a35369f3ca263b3 |
| derive_more-impl | 2.1.1 | MIT | 8a35369f3ca263b3 |
| digest | 0.10.7 | MIT OR Apache-2.0 | a9040321c3712d8f, 9e0dfd2dd4173a53 |
| digest | 0.11.3 | MIT OR Apache-2.0 | a9040321c3712d8f, af59cea35d7f5e27 |
| directories | 6.0.0 | MIT OR Apache-2.0 | d3174ad63e721d4c, 11955c617c19899b |
| dirs | 6.0.0 | MIT OR Apache-2.0 | d3174ad63e721d4c, 6a2e0ade09a7d5f8 |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 | d3174ad63e721d4c, 6a2e0ade09a7d5f8 |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | MISSING |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| downcast-rs | 2.0.2 | MIT OR Apache-2.0 | 8173d5c29b4f956d, fb252fecf98d9af8 |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | a2010f343487d3f7 |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| dynasm | 5.1.0 | MPL-2.0 | MISSING |
| dynasmrt | 5.1.0 | MPL-2.0 | MISSING |
| ecdsa | 0.16.9 | Apache-2.0 OR MIT | 78779d420019e6b4, bdebaf9156a298f8 |
| ed25519 | 2.2.3 | Apache-2.0 OR MIT | 78779d420019e6b4, b3470648aff02beb |
| ed25519-dalek | 2.2.0 | BSD-3-Clause | 7a313964a6e05079 |
| educe | 0.4.23 | MIT | 6182f32e16ddbf33 |
| either | 1.17.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| either | 1.18.0 | MIT OR Apache-2.0 | 7576269ea71f767b, a60eea8175145316 |
| elliptic-curve | 0.13.8 | Apache-2.0 OR MIT | a9040321c3712d8f, d27687b51f287482 |
| enum-ordinalize | 3.1.15 | MIT | 6182f32e16ddbf33 |
| enum_dispatch | 0.3.13 | MIT OR Apache-2.0 | 1e5d3ddaf5cbc111 |
| enumset | 1.1.14 | MIT/Apache-2.0 | a60eea8175145316, c87c7f72fd595c10 |
| enumset_derive | 0.15.0 | MIT/Apache-2.0 | a60eea8175145316, c87c7f72fd595c10 |
| equivalent | 1.0.2 | Apache-2.0 OR MIT | a60eea8175145316, 7365cc8878a1d7ce |
| equix | 0.7.1 | LGPL-3.0-only | MISSING |
| erased-serde | 0.4.10 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| errno | 0.3.14 | MIT OR Apache-2.0 | a60eea8175145316, 8764a597675778dd |
| event-listener | 2.5.3 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| extend | 1.2.0 | MIT | db0efd0bb80126f3 |
| fallible-iterator | 0.3.0 | MIT/Apache-2.0 | c6596eb7be8581c1, 0816e154b159ba25 |
| fallible-streaming-iterator | 0.1.9 | MIT/Apache-2.0 | c6596eb7be8581c1, 8dcec5569a9be5b0 |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | 0d542e0c8804e39a, c77a4cf9da729987 |
| ff | 0.13.1 | MIT/Apache-2.0 | 3708458dee7f359a, 8d0c1d1d4b2bebf5 |
| fiat-crypto | 0.2.9 | MIT OR Apache-2.0 OR BSD-1-Clause | 6c935d087a2992d0, 9eacbcb81be66084, 0c1240e29b4a2c52, 0034712d5e97a4f5 |
| figment | 0.10.19 | MIT OR Apache-2.0 | 62c7a1e35f564068, 361df454e66f5cd7 |
| filetime | 0.2.29 | MIT/Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| find-msvc-tools | 0.1.9 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| find-msvc-tools | 0.1.11 | MIT OR Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| fixed-capacity-vec | 1.0.1 | MIT OR Apache-2.0 | cfc7749b96f63bd3, 9d1a840ab8c72979 |
| flagset | 0.4.7 | Apache-2.0 | cfc7749b96f63bd3 |
| flate2 | 1.1.10 | MIT OR Apache-2.0 | 025436edff4cfcdd, a60eea8175145316 |
| flate2 | 1.1.9 | MIT OR Apache-2.0 | a60eea8175145316, 025436edff4cfcdd |
| fluid-let | 1.0.0 | MIT | 340690752c0edc17 |
| fnv | 1.0.7 | Apache-2.0 / MIT | a60eea8175145316, 65fdb6c76cd61612 |
| foldhash | 0.1.5 | Zlib | b1181a40b2a7b25c |
| foldhash | 0.2.0 | Zlib | b1181a40b2a7b25c |
| font8x8 | 0.3.1 | MIT | 47d9e9e9a4c54af1 |
| form_urlencoded | 1.2.2 | MIT OR Apache-2.0 | a60eea8175145316, 20c7855c364d57ea |
| fs-mistrust | 0.15.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| fs-mistrust | 0.16.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| fs_extra | 1.3.0 | MIT | 251ea8ccb1205ce5 |
| fslock-guard | 0.8.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| fslock-guard | 0.9.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| funty | 2.0.0 | MIT | f790cc576999f599 |
| futures | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-await-test | 0.3.0 | MIT | MISSING |
| futures-await-test-macro | 0.3.0 | MIT | MISSING |
| futures-channel | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-copy | 0.4.2 | MIT OR Apache-2.0 | e40081d18f17b678 |
| futures-copy | 0.5.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| futures-core | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-executor | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-io | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-lite | 2.6.1 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91, 6226d0632e2e1a80 |
| futures-macro | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-rustls | 0.26.0 | MIT/Apache-2.0 | 99864c445c106e20, 8ef00f37f3b49f38 |
| futures-sink | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-task | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-util | 0.3.33 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | 275c491d6d116055, 6652c868f35dfe5e |
| generic-array | 0.14.7 | MIT | ad4fcfaf8d5b12b9 |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | aaff376532ea30a0, 42fa16951ce7f24b |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | aaff376532ea30a0, 29e9fe5074bd27e0 |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | aaff376532ea30a0, 523a42c25d245dde |
| getset | 0.1.7 | MIT | 002c2696d92b5c8c |
| glob-match | 0.2.1 | MIT | e783584a3977649d |
| group | 0.13.0 | MIT/Apache-2.0 | 7429802d3e67e330, a60eea8175145316, 23f18e03dc49df91 |
| growable-bloom-filter | 2.1.1 | MIT | d57a4bdab7495e7c |
| h2 | 0.4.16 | MIT | b21623012e6c453d |
| hashbrown | 0.12.3 | MIT OR Apache-2.0 | a60eea8175145316, ff8f68cb076caf8c |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | a60eea8175145316, ff8f68cb076caf8c |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | a60eea8175145316, ff8f68cb076caf8c |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | a60eea8175145316, ff8f68cb076caf8c |
| hashlink | 0.11.1 | MIT OR Apache-2.0 | c144680885b29e47, e915669a595b11a2 |
| hashx | 0.9.1 | LGPL-3.0-only | MISSING |
| heck | 0.5.0 | MIT OR Apache-2.0 | a60eea8175145316, 7b63ecd5f1902af1 |
| hermit-abi | 0.5.2 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| hex | 0.4.3 | MIT OR Apache-2.0 | c6596eb7be8581c1, f7bdb3426d045cd5 |
| hex-literal | 1.1.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 054aa61c4259f18e |
| hkdf | 0.12.4 | MIT OR Apache-2.0 | 59013a5c8d3a19c2, d288f9c9b4590446 |
| hmac | 0.12.1 | MIT OR Apache-2.0 | a9040321c3712d8f, 9e0dfd2dd4173a53 |
| hostname-validator | 1.1.1 | MIT | 97c6b886c115baca |
| http | 1.5.0 | MIT OR Apache-2.0 | 8bb1b50b0e5c9399, dc91f8200e4b2a1f |
| http-body | 1.1.0 | MIT | 248378d0a3383c17 |
| http-body-util | 0.1.4 | MIT | 248378d0a3383c17 |
| httparse | 1.10.1 | MIT OR Apache-2.0 | a60eea8175145316, 391a5396cec6230b |
| httpdate | 1.0.3 | MIT OR Apache-2.0 | 4d10fe5f3aa176b0, 934887691e05d69d |
| humantime | 2.4.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, f6deca8261a8f4a3 |
| humantime-serde | 1.1.1 | MIT OR Apache-2.0 | a60eea8175145316, 78ca929d597a83f0 |
| hybrid-array | 0.4.14 | MIT OR Apache-2.0 | a9040321c3712d8f, 70c9d40f1f9545c3 |
| hybrid-array | 0.4.15 | MIT OR Apache-2.0 | a9040321c3712d8f, 70c9d40f1f9545c3 |
| hyper | 1.11.0 | MIT | 2d01890414494742 |
| hyper-util | 0.1.20 | MIT | 9e0a97848ea543ae |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | 696759d65dfe558f, da28ccc6b158fc2d |
| iana-time-zone-haiku | 0.1.2 | MIT OR Apache-2.0 | 696759d65dfe558f, da28ccc6b158fc2d |
| icu_collections | 2.2.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_collections | 2.3.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_locale_core | 2.2.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_locale_core | 2.3.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_normalizer | 2.2.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_normalizer | 2.3.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_normalizer_data | 2.2.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_normalizer_data | 2.3.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_properties | 2.2.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_properties | 2.3.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_properties_data | 2.2.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_properties_data | 2.3.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_provider | 2.2.0 | Unicode-3.0 | f367c1b8e1aa2624 |
| icu_provider | 2.3.1 | Unicode-3.0 | f367c1b8e1aa2624 |
| ident_case | 1.0.1 | MIT/Apache-2.0 | 508a77d2e7b51d98 |
| idna | 1.1.0 | MIT OR Apache-2.0 | a60eea8175145316, b38f11f6096706e6 |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | a60eea8175145316, 8b43ce8accd61e9d |
| imara-diff | 0.2.0 | Apache-2.0 | a60eea8175145316 |
| indexmap | 1.9.3 | Apache-2.0 OR MIT | a60eea8175145316, ecc269ef87fd38a1 |
| indexmap | 2.14.1 | Apache-2.0 OR MIT | a60eea8175145316, ecc269ef87fd38a1 |
| indexmap | 2.14.0 | Apache-2.0 OR MIT | a60eea8175145316, ecc269ef87fd38a1 |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | a60eea8175145316, ecc269ef87fd38a1 |
| inotify | 0.11.4 | ISC | 7f78b31de4e7a3e2 |
| inotify | 0.11.5 | ISC | 7f78b31de4e7a3e2 |
| inotify-sys | 0.1.8 | ISC | f68878c9ca61b25d |
| inout | 0.1.4 | MIT OR Apache-2.0 | a9040321c3712d8f, 304b898acad7f02e |
| inout | 0.2.2 | MIT OR Apache-2.0 | a9040321c3712d8f, a07fcacc3c60de4d |
| inventory | 0.3.24 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| ipnet | 2.12.1 | MIT OR Apache-2.0 | 87d9feb9238c6bd8, 47dc9ff29128ddfb |
| iprange | 0.6.7 | MIT | 9272059e029315cb |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| itertools | 0.14.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| itertools | 0.15.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| itoa | 1.0.18 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| jni | 0.22.4 | MIT OR Apache-2.0 | MISSING |
| jni-macros | 0.22.4 | MIT OR Apache-2.0 | MISSING |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | c6596eb7be8581c1, 1d85bd754b04ceec |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | MISSING |
| jobserver | 0.1.35 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| js-sys | 0.3.103 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| k12 | 0.3.0 | Apache-2.0 OR MIT | a9040321c3712d8f, 0b287b0c9672e85c |
| keccak | 0.1.6 | Apache-2.0 OR MIT | a9040321c3712d8f, bdebaf9156a298f8 |
| keccak | 0.2.2 | Apache-2.0 OR MIT | 8c7516d4b27b1e49, a9040321c3712d8f |
| keccak | 0.2.0 | Apache-2.0 OR MIT | a9040321c3712d8f, bdebaf9156a298f8 |
| kqueue | 1.2.0 | MIT | 9dc7535841863372 |
| kqueue-sys | 1.1.2 | MIT | 9dc7535841863372 |
| kv-log-macro | 1.0.7 | MIT OR Apache-2.0 | b00ec75cd7ef2a62, ce688e08d0454a03 |
| lazy_static | 1.5.0 | MIT OR Apache-2.0 | a60eea8175145316, 0621878e61f0d0fd |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| libc | 0.2.189 | MIT OR Apache-2.0 | 62c7a1e35f564068, 123a331b5dbf04c3 |
| libc | 0.2.190 | MIT OR Apache-2.0 | 62c7a1e35f564068, 123a331b5dbf04c3 |
| liblzma | 0.4.7 | MIT OR Apache-2.0 | a60eea8175145316, a90e2da47bdc152c |
| liblzma | 0.4.8 | MIT OR Apache-2.0 | a60eea8175145316, a90e2da47bdc152c |
| liblzma-sys | 0.4.7 | MIT OR Apache-2.0 | a60eea8175145316, a90e2da47bdc152c, 616a3ad264ce29b8, 0b01625d853911cd, edaef632cbb643e4, 3972dc9744f6499f, 20e50fe7aae3e563, 2b3fa1d23cb2ab08 |
| liblzma-sys | 0.4.8 | MIT OR Apache-2.0 | 01e6df90d71d591f, 0b01625d853911cd, 20e50fe7aae3e563, 2b3fa1d23cb2ab08, 3972dc9744f6499f, 616a3ad264ce29b8, a60eea8175145316, a90e2da47bdc152c, edaef632cbb643e4 |
| libm | 0.2.16 | MIT | 3823dda7cf046602 |
| libredox | 0.1.19 | MIT | 8d073a6a80d1ef2d |
| libsqlite3-sys | 0.37.0 | MIT | c10c1f2733754647, ea4fcb309f14a220 |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 3290ae0fbc9ddb77, a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| litemap | 0.8.2 | Unicode-3.0 | f367c1b8e1aa2624 |
| litemap | 0.8.3 | Unicode-3.0 | f367c1b8e1aa2624 |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | a60eea8175145316, c9a75f18b9ab2927 |
| log | 0.4.33 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| log | 0.4.34 | MIT OR Apache-2.0 | 6485b8ed310d3f03, a60eea8175145316 |
| matchers | 0.2.0 | MIT | a47129d738752a6a |
| matchit | 0.8.4 | MIT AND BSD-3-Clause | de701d0618d694fe, 162ce11ad71338d0 |
| memchr | 2.8.3 | Unlicense OR MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| memmap2 | 0.9.11 | MIT OR Apache-2.0 | 04ea4849dba9dcae, 0d25d03b5ab49576 |
| merlin | 3.0.0 | MIT | a23decac74ff3509 |
| metrics | 0.24.6 | MIT | efab6bad93b11c2a |
| mime | 0.3.17 | MIT OR Apache-2.0 | a60eea8175145316, df9cfd06d8a44d9a |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 | 8173d5c29b4f956d, 23f18e03dc49df91, dbe1fff0fb1314b6 |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | 4108245a1f2df9d4, 0d542e0c8804e39a, 799e9ca9d179295e, 0a54e647fe541046 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | 0a54e647fe541046, 0d542e0c8804e39a, 4108245a1f2df9d4, 799e9ca9d179295e |
| mio | 1.2.2 | MIT | 07919255c7e04793 |
| native-tls | 0.2.18 | MIT OR Apache-2.0 | c6596eb7be8581c1, f2ad7982ddbfa8c4 |
| nix | 0.31.3 | MIT | 66e3ee1fa7f909ad |
| nom | 7.1.3 | MIT | 4dbda04344456f09 |
| nonany | 0.3.0 | MIT OR Apache-2.0 | 00cf6bb77f1553c3, 508a77d2e7b51d98 |
| notify | 8.2.0 | CC0-1.0 | e0456cbab4f7b5e7 |
| notify-types | 2.1.0 | MIT OR Apache-2.0 | b5b413d7421d728c, b63e167d61ced1d8 |
| ntapi | 0.4.3 | Apache-2.0 OR MIT | cf90d659de5c1e64, 11a7964ccc0dd115 |
| nu-ansi-term | 0.50.3 | MIT | cfdb7491dfa8800a |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| num-bigint-dig | 0.8.6 | MIT/Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | 0d542e0c8804e39a, e2e245f2b566d0bf |
| num-integer | 0.1.46 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | 6485b8ed310d3f03, a60eea8175145316 |
| num-iter | 0.1.46 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| num_enum | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | 62c7a1e35f564068, 0be96d891d00e0ae, 23f18e03dc49df91 |
| num_enum_derive | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | 62c7a1e35f564068, 0be96d891d00e0ae, 23f18e03dc49df91 |
| objc2 | 0.6.4 | MIT | MISSING |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MISSING |
| objc2-encode | 4.1.0 | MIT | MISSING |
| objc2-io-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MISSING |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| oneshot-fused-workaround | 0.7.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| oneshot-fused-workaround | 0.8.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| openssl-probe | 0.2.1 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| option-ext | 0.2.0 | MPL-2.0 | 66a3107d5ad6a058 |
| ordered-float | 2.10.1 | MIT | f7715d38a3fa1b4a |
| os_str_bytes | 6.6.1 | MIT OR Apache-2.0 | d74c50107edec8c4, a6cba85bc92e0cff, 87e0f94be73bbdcc |
| p256 | 0.13.2 | Apache-2.0 OR MIT | a9040321c3712d8f, 233b95ccbf90dc67 |
| p384 | 0.13.1 | Apache-2.0 OR MIT | a9040321c3712d8f, 02168781a5b59970 |
| p521 | 0.13.3 | Apache-2.0 OR MIT | a9040321c3712d8f, d27687b51f287482 |
| parking | 2.2.1 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91, 9a6d7a3c1b8edcc7 |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | a60eea8175145316, c9a75f18b9ab2927 |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | a60eea8175145316, c9a75f18b9ab2927 |
| paste | 1.0.15 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| pem | 3.0.6 | MIT | b7c76ff4466a3aeb |
| pem-rfc7468 | 0.7.0 | Apache-2.0 OR MIT | a9040321c3712d8f, 90c503b61dee04e1 |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | a60eea8175145316, b38f11f6096706e6 |
| phf | 0.14.0 | MIT | 0ab4d106b6faac07 |
| phf_generator | 0.14.0 | MIT | 0ab4d106b6faac07 |
| phf_macros | 0.14.0 | MIT | 0ab4d106b6faac07 |
| phf_shared | 0.14.0 | MIT | 0ab4d106b6faac07 |
| pin-project | 1.1.13 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| pin-project-internal | 1.1.13 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT | 0d542e0c8804e39a, 23f18e03dc49df91 |
| pin-utils | 0.1.0 | MIT OR Apache-2.0 | a4db788775cb25f2, 28802412d2bfbafe |
| piper | 0.2.5 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| pkcs1 | 0.7.5 | Apache-2.0 OR MIT | a9040321c3712d8f, c995204cc6bad2ed |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT | a9040321c3712d8f, ad64fcb9589f1627 |
| pkg-config | 0.3.33 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | 378f5840b258e277, a60eea8175145316 |
| png | 0.18.1 | MIT OR Apache-2.0 | a60eea8175145316, eaf40297c75da471 |
| polling | 3.11.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| polyval | 0.7.3 | Apache-2.0 OR MIT | a9040321c3712d8f, b8c6939380a400f5 |
| postage | 0.5.0 | MIT | d4a0afb0c4ac483f |
| potential_utf | 0.1.5 | Unicode-3.0 | f367c1b8e1aa2624 |
| potential_utf | 0.1.6 | Unicode-3.0 | f367c1b8e1aa2624 |
| powerfmt | 0.2.0 | MIT OR Apache-2.0 | 155420c6403d4e0f, 070dbc7dda03a292 |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | 0218327e7a480793, 4cada0bd02ea3692 |
| primeorder | 0.13.6 | Apache-2.0 OR MIT | a9040321c3712d8f, 233b95ccbf90dc67 |
| priority-queue | 2.7.0 | LGPL-3.0-or-later OR MPL-2.0 | c73cc0c27b0f24d5 |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | 8ada45cd9f843acf, 23f18e03dc49df91 |
| proc-macro-error-attr3 | 3.1.0 | MIT OR Apache-2.0 | 6fd0f3522047150c, 544b3aed1fd723d0 |
| proc-macro-error3 | 3.1.0 | MIT OR Apache-2.0 | 9e7dc31602dced02, 4d6bf8cef395998b |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| pwd-grp | 1.0.2 | MIT | 46bdad5831281193 |
| quote | 1.0.47 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | MISSING |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | MISSING |
| radium | 0.7.0 | MIT | 13f4cc9fbc8d4a44 |
| rand | 0.10.2 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rand | 0.8.8 | MIT OR Apache-2.0 | 209fbbe0ad52d923, 35242e7a83f69875 |
| rand | 0.8.7 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rand | 0.9.5 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rand_chacha | 0.10.0 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | 90eb64f0279b0d94, aaff376532ea30a0, 209fbbe0ad52d923 |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | 92b81db30f7ab6d6, 6df43f6f4b5d4587, 8b6e9feec03e7c9a |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 6df43f6f4b5d4587, 209fbbe0ad52d923 |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 6df43f6f4b5d4587, 209fbbe0ad52d923 |
| rand_jitter | 0.6.1 | MIT OR Apache-2.0 | 90eb64f0279b0d94, 35242e7a83f69875, 209fbbe0ad52d923 |
| rangemap | 1.7.1 | MIT/Apache-2.0 | 1c7745cc26c7294b, 29a4c3823ee29ee5 |
| rangemap | 1.8.0 | MIT/Apache-2.0 | 1c7745cc26c7294b, 29a4c3823ee29ee5 |
| rdrand | 0.9.0 | ISC | 00d7b0c8bf95ea93 |
| redox_syscall | 0.5.18 | MIT | efcfee7981ff7243 |
| redox_users | 0.5.2 | MIT | e6a8ae2d79608378 |
| ref-cast | 1.0.26 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| ref-cast-impl | 1.0.26 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| regex | 1.13.1 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| regex-automata | 0.4.16 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03 |
| regex-automata | 0.4.18 | MIT OR Apache-2.0 | 6485b8ed310d3f03, a60eea8175145316 |
| regex-syntax | 0.8.11 | MIT OR Apache-2.0 | a60eea8175145316, 6485b8ed310d3f03, 74db5baf44a41b10 |
| reqwest | 0.13.4 | MIT OR Apache-2.0 | 751963a8b88c0e3a, dd87e27dfbaa888c |
| reseeding_rng | 0.10.7 | Apache-2.0 | c71d239df91726fc |
| retry-error | 0.13.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| retry-error | 0.14.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| rfc6979 | 0.4.0 | Apache-2.0 OR MIT | 78779d420019e6b4, bdebaf9156a298f8 |
| ring | 0.17.14 | Apache-2.0 AND ISC | b3d734001a94efff, 005fc765ddc5115d, f025ccfb7dfb6bdf, a60eea8175145316, 6ee2ed6c77710de9, 9eacbcb81be66084 |
| rlimit | 0.11.0 | MIT | c7dc98fff98de123 |
| rsa | 0.9.10 | MIT OR Apache-2.0 | 769f80b5bcb42ed0, 30fefc3a7d6a0041 |
| rsqlite-vfs | 0.1.1 | MIT | MISSING |
| rusqlite | 0.39.0 | MIT | c10c1f2733754647 |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | a60eea8175145316, c9a75f18b9ab2927 |
| rusticata-macros | 4.1.0 | MIT/Apache-2.0 | a60eea8175145316, a5c61b93b6ee1d10 |
| rustix | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 377c2e7c53250cc5, a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| rustix-linux-procfs | 0.1.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 23f18e03dc49df91, d415a86ccfd79412 |
| rustls | 0.23.43 | Apache-2.0 OR ISC OR MIT | a60eea8175145316, 7cfafc877eccc46c, 709e3175b4212f7b |
| rustls | 0.23.45 | Apache-2.0 OR ISC OR MIT | 709e3175b4212f7b, 7cfafc877eccc46c, a60eea8175145316 |
| rustls-pki-types | 1.15.1 | MIT OR Apache-2.0 | 45fd05c4865e7c35, 9117d922e6671255 |
| rustls-webpki | 0.103.13 | ISC | 5b698ca13897be3a |
| rustls-webpki | 0.103.15 | ISC | 5b698ca13897be3a |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| safelog | 0.9.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| safelog | 0.10.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| same-file | 1.0.6 | Unlicense/MIT | 01c266bced4a434d, cb3c929a05e6cbc9, 7e12e5df4bae12cb |
| sanitize-filename | 0.6.0 | MIT | a249b5a876d5dd10 |
| saturating-time | 0.4.0 | MIT OR Apache-2.0 | c71d239df91726fc, b5a44cc0b356a4dc |
| saturating-time | 0.5.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| schannel | 0.1.29 | MIT | aa72991ac35b4de0 |
| schemars | 0.9.0 | MIT | 1954992a2b32e8a2 |
| schemars | 1.2.2 | MIT | 1954992a2b32e8a2 |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | a60eea8175145316, fb77f0a9c53e473a |
| sdl2 | 0.38.0 | MIT | df7af208e28b219a, 5602aff9a3de6c6b |
| sdl2-sys | 0.38.0 | MIT AND Zlib | 9928507f684c1965, 77edc2b8cb8d4eeb, 5059bc9c2f37b7e7, 30eb1bef29b46f8b, 8ceb4b9ee5adedde, fb5436aa63d1b71a, 7d3b087c34f35d4d, f7d74004cc75778c, d5a549e4a7b88cb6, b7e8b9d8656d5216, 8f51fea26cd6afd2 |
| sec1 | 0.7.3 | Apache-2.0 OR MIT | a9040321c3712d8f, 4a883ecc3bb1010f |
| secmem-proc | 0.3.8 | MIT OR Apache-2.0 | 0a991983affbf137, 4d10fe5f3aa176b0, 6827f279c9fc79c3 |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | a60eea8175145316, 91e934255ba3b2f2 |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | a60eea8175145316, 91e934255ba3b2f2 |
| semver | 1.0.28 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde | 1.0.229 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde-value | 0.7.0 | MIT | 494d714b99fdedc1 |
| serde_bytes | 0.11.19 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_ignored | 0.1.14 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_json | 1.0.151 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| serde_spanned | 0.6.9 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| serde_spanned | 1.1.1 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| serde_with | 3.21.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| serde_with | 3.22.0 | MIT OR Apache-2.0 | 7576269ea71f767b, a60eea8175145316 |
| serde_with_macros | 3.21.0 | MIT OR Apache-2.0 | a60eea8175145316, 7576269ea71f767b |
| serde_with_macros | 3.22.0 | MIT OR Apache-2.0 | 7576269ea71f767b, a60eea8175145316 |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | a9040321c3712d8f, b4eb00df6e2a4d22 |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | a9040321c3712d8f, b4eb00df6e2a4d22 |
| sha2 | 0.11.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 831e0f43ad0bf014 |
| sha3 | 0.10.9 | MIT OR Apache-2.0 | a9040321c3712d8f, f18f6229547ab07f |
| sha3 | 0.12.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 6462612d92b86138 |
| sharded-slab | 0.1.7 | MIT | eafbfa606bc005ed |
| shellexpand | 3.1.2 | MIT/Apache-2.0 | a60eea8175145316, c3fbe6b3ba4ffe05 |
| shlex | 2.0.1 | MIT OR Apache-2.0 | 553fffcd9b1cb158, 4455bf75a9115410 |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 | a60eea8175145316, 503558bfefe66ca1 |
| signature | 2.2.0 | Apache-2.0 OR MIT | a9040321c3712d8f, b3470648aff02beb |
| simd-adler32 | 0.3.10 | MIT | 42a35170233e83e1 |
| simd_cesu8 | 1.2.0 | Apache-2.0 OR MIT | a60eea8175145316, 23f18e03dc49df91 |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | 0cec06e0e55fbc3d, 1847e0e0698142ed |
| siphasher | 1.0.3 | MIT/Apache-2.0 | c962ee4d1d05ddc1 |
| slab | 0.4.12 | MIT | 8ce0830173fdac60 |
| slotmap | 1.1.1 | Zlib | 6cec81441b2ab2b5 |
| slotmap-careful | 0.8.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| slotmap-careful | 0.9.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| smallvec | 1.15.2 | MIT OR Apache-2.0 | a60eea8175145316, 0b28172679e0009b |
| smallvec | 1.16.0 | MIT OR Apache-2.0 | 0b28172679e0009b, a60eea8175145316 |
| socket2 | 0.6.5 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| spin | 0.9.9 | MIT | 6ac8711fb340c62c |
| spki | 0.7.3 | Apache-2.0 OR MIT | a9040321c3712d8f, c995204cc6bad2ed |
| sponge-cursor | 0.1.0 | MIT OR Apache-2.0 | a9040321c3712d8f, 083cb05a34eb9c78 |
| sqlite-wasm-rs | 0.5.5 | MIT | e1c1975c3474cce3 |
| ssh-cipher-fork-arti | 0.2.0 | Apache-2.0 OR MIT | a9040321c3712d8f, df5a6e5866476bce |
| ssh-encoding-fork-arti | 0.2.0 | Apache-2.0 OR MIT | a9040321c3712d8f, c995204cc6bad2ed |
| ssh-key-fork-arti | 0.6.7 | Apache-2.0 OR MIT | a9040321c3712d8f, 33f702959c0ea91c |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | a60eea8175145316, 5e05b024f653a5ce |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | cfc7749b96f63bd3, ea084a2373ebc1f0 |
| strsim | 0.10.0 | MIT | 1e697ce8d21401fb |
| strsim | 0.11.1 | MIT | 1e697ce8d21401fb |
| strum | 0.28.0 | MIT | 8bce3b45e49ecd14 |
| strum_macros | 0.28.0 | MIT | 8bce3b45e49ecd14 |
| subtle | 2.6.1 | BSD-3-Clause | d1fc1bc0d155df60 |
| symlink | 0.1.0 | MIT/Apache-2.0 | edb9885b41e48517, a60eea8175145316, b85cb7b51c3f8d60 |
| syn | 1.0.109 | MIT OR Apache-2.0 | a60eea8175145316, 23f18e03dc49df91 |
| syn | 3.0.4 | MIT OR Apache-2.0 | 23f18e03dc49df91, 62c7a1e35f564068 |
| syn | 2.0.119 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| syn | 3.0.3 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| syn | 3.0.6 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| sync_wrapper | 1.0.2 | Apache-2.0 | 0d542e0c8804e39a |
| synstructure | 0.13.2 | MIT | 219920e865eee70b |
| sysinfo | 0.38.4 | MIT | 1f14f9ce70a5fded |
| tap | 1.0.1 | MIT | 8b4e95f5cf0dc402 |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | a60eea8175145316, 8b427f5bc5017645 |
| terminal_size | 0.4.4 | MIT OR Apache-2.0 | c6596eb7be8581c1, bc8dcbbd559a61b8 |
| test-temp-dir | 0.8.1 | MIT OR Apache-2.0 | MISSING |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| thiserror | 2.0.20 | MIT OR Apache-2.0 | 23f18e03dc49df91, 62c7a1e35f564068 |
| thiserror | 2.0.19 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| thiserror-impl | 2.0.20 | MIT OR Apache-2.0 | 23f18e03dc49df91, 62c7a1e35f564068 |
| thiserror-impl | 2.0.19 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| thread_local | 1.1.10 | MIT OR Apache-2.0 | a60eea8175145316, c9a75f18b9ab2927 |
| time | 0.3.55 | MIT OR Apache-2.0 | 0d542e0c8804e39a, 2537228d9a1b44a5 |
| time-core | 0.1.9 | MIT OR Apache-2.0 | 0d542e0c8804e39a, 2537228d9a1b44a5 |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | 0d542e0c8804e39a, 2537228d9a1b44a5 |
| tinystr | 0.8.3 | Unicode-3.0 | f367c1b8e1aa2624 |
| tinystr | 0.8.4 | Unicode-3.0 | f367c1b8e1aa2624 |
| tinyvec | 1.12.0 | Zlib OR Apache-2.0 OR MIT | cfc7749b96f63bd3, fd80a26fbb3f644a, 84b34dd7608f7fb9 |
| tinyvec_macros | 0.1.1 | MIT OR Apache-2.0 OR Zlib | 4f44572785f35152, 1dd8eca0f83669e7, 41ace205715d9f19 |
| tls_codec | 0.4.2 | Apache-2.0 OR MIT | a9040321c3712d8f, 904801faf3f18503 |
| tls_codec_derive | 0.4.2 | Apache-2.0 OR MIT | a9040321c3712d8f, 904801faf3f18503 |
| tokio | 1.53.1 | MIT | 253cd04c6714889d |
| tokio-macros | 2.7.2 | MIT | 0b83dc40cba89b99 |
| tokio-util | 0.7.19 | MIT | 253cd04c6714889d |
| toml | 0.8.23 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml | 1.1.4+spec-1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml | 1.1.6+spec-1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml_datetime | 1.1.1+spec-1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml_edit | 0.22.27 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml_edit | 0.25.13+spec-1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml_parser | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml_write | 0.1.2 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| toml_writer | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | c6596eb7be8581c1, 6efb0476a1cc0850 |
| tor-async-utils | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-async-utils | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-basic-utils | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-basic-utils | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-bytes | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-bytes | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cell | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cell | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cert | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-cert | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-chanmgr | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-chanmgr | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-checkable | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-checkable | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-circmgr | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-circmgr | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-path | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-path | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-shared | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-config-shared | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-consdiff | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-consdiff | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirclient | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirclient | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dircommon | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dircommon | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirmgr | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-dirmgr | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-error | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-error | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-general-addr | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-general-addr | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-geoip-db | 0.1.0-pre2 | MIT OR Apache-2.0 | MISSING |
| tor-guardmgr | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-guardmgr | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hsclient | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hsclient | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hscrypto | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hscrypto | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-hsservice | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-key-forge | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-key-forge | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-keymgr | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-keymgr | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-linkspec | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-linkspec | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-llcrypto | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-llcrypto | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-log-ratelim | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-log-ratelim | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota-cost | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-memquota-cost | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdir | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdir | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdoc | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-netdoc | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-persist | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-persist | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-proto | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-proto | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-protover | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-protover | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-relay-selection | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-relay-selection | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rtcompat | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rtcompat | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rtmock | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-rtmock | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-socksproto | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-socksproto | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-units | 0.46.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tor-units | 0.47.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| tower | 0.5.3 | MIT | 4249c8e6c5ebb85f |
| tower-http | 0.6.11 | MIT | 5049cf464977eff4 |
| tower-layer | 0.3.3 | MIT | 4249c8e6c5ebb85f |
| tower-service | 0.3.3 | MIT | 4249c8e6c5ebb85f |
| tracing | 0.1.44 | MIT | 898b1ae9821e98da |
| tracing-appender | 0.2.5 | MIT | 898b1ae9821e98da |
| tracing-attributes | 0.1.31 | MIT | 898b1ae9821e98da |
| tracing-core | 0.1.36 | MIT | 898b1ae9821e98da, 58545fed1565e42d |
| tracing-log | 0.2.0 | MIT | 898b1ae9821e98da |
| tracing-subscriber | 0.3.23 | MIT | 898b1ae9821e98da |
| tracing-test | 0.2.6 | MIT | 62c7a1e35f564068, eb8a21ef72ad9696 |
| tracing-test-macro | 0.2.6 | MIT | 62c7a1e35f564068, eb8a21ef72ad9696 |
| try-lock | 0.2.5 | MIT | c816a0749cdc6bf0 |
| typed-index-collections | 3.5.0 | MIT OR Apache-2.0 | 62c7a1e35f564068, ce0d717138736414 |
| typeid | 1.0.3 | MIT OR Apache-2.0 | 62c7a1e35f564068, 23f18e03dc49df91 |
| typenum | 1.20.1 | MIT OR Apache-2.0 | db11fec9946737df, 516b24e051bf5630, a825bd853ab71619 |
| uncased | 0.9.10 | MIT OR Apache-2.0 | 62c7a1e35f564068, 361df454e66f5cd7 |
| unicode-ident | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | 62c7a1e35f564068, 23f18e03dc49df91, f7db81051789b729 |
| unicode-ident | 1.0.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | 62c7a1e35f564068, 23f18e03dc49df91, f7db81051789b729 |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | 23860c2a7b5d96b2, a60eea8175145316, 7b63ecd5f1902af1 |
| unicode-width | 0.2.2 | MIT OR Apache-2.0 | 23860c2a7b5d96b2, a60eea8175145316, 7b63ecd5f1902af1 |
| unicode-xid | 0.2.6 | MIT OR Apache-2.0 | 23860c2a7b5d96b2, a60eea8175145316, 7b63ecd5f1902af1 |
| universal-hash | 0.6.1 | MIT OR Apache-2.0 | a9040321c3712d8f, efa52eb70a774b62 |
| untrusted | 0.9.0 | ISC | 7abd9b6960dcf7d4 |
| unty | 0.0.4 | MIT OR Apache-2.0 | 3f47a6c231b98782, fa520317a5a667e0 |
| url | 2.5.8 | MIT OR Apache-2.0 | a60eea8175145316, b38f11f6096706e6 |
| utf8_iter | 1.0.4 | Apache-2.0 OR MIT | c30152c94a6d75e0, cfc7749b96f63bd3, 3fa4ca83dcc92378 |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | 62c7a1e35f564068, e4c9b06fa850cb9b |
| valuable | 0.1.1 | MIT | MISSING |
| vcpkg | 0.2.15 | MIT/Apache-2.0 | 3708458dee7f359a, ff7d99434986ba68 |
| version-compare | 0.1.1 | MIT | cedfcc7ace1639ad |
| version_check | 0.9.5 | MIT/Apache-2.0 | a60eea8175145316, b7e650f3fce5c532 |
| visibility | 0.1.1 | Zlib OR MIT OR Apache-2.0 | b72b2d40a984de67, 50d26cd90660ea5d, b405b5dbae5d4473, 23f99ac423f5950b |
| void | 1.0.2 | MIT | cdc52ff9219a75ec |
| vt100 | 0.16.2 | MIT | 53a04b0a11073f3d |
| vte | 0.15.0 | Apache-2.0 OR MIT | 62c7a1e35f564068, e4c9b06fa850cb9b |
| walkdir | 2.5.0 | Unlicense/MIT | 01c266bced4a434d, 0f96a83840e146e4, 7e12e5df4bae12cb |
| want | 0.3.1 | MIT | a65f5d0a945d2677 |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| wasix | 0.13.2 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| wasm-bindgen | 0.2.126 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-macro | 0.2.126 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-macro-support | 0.2.126 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| wasm-bindgen-shared | 0.2.126 | MIT OR Apache-2.0 | a60eea8175145316, 378f5840b258e277 |
| weak-table | 0.4.0 | MIT | c33c7d26bc415a90 |
| web-time | 1.1.0 | MIT OR Apache-2.0 | 54a744942eb3fa63, f428305bbf2e70fb |
| web-time-compat | 0.2.1 | MIT OR Apache-2.0 | e40081d18f17b678 |
| web-time-compat | 0.3.0 | MIT OR Apache-2.0 | e40081d18f17b678 |
| winapi | 0.3.9 | MIT/Apache-2.0 | b40930bbcf80744c, ce7bc3499fee93d5 |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | MISSING |
| winapi-util | 0.1.11 | Unlicense OR MIT | 01c266bced4a434d, cb3c929a05e6cbc9, 7e12e5df4bae12cb |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | MISSING |
| windows | 0.62.2 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-sys | 0.60.2 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-targets | 0.53.5 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_aarch64_gnullvm | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_aarch64_msvc | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_gnu | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_gnullvm | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_i686_msvc | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_gnu | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_gnullvm | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| windows_x86_64_msvc | 0.53.1 | MIT OR Apache-2.0 | c16f8dcf1a368b83, c2cfccb812fe4821 |
| winnow | 0.7.15 | MIT | cb5aedb296c5246d |
| winnow | 1.0.4 | MIT | cb5aedb296c5246d |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | a60eea8175145316, 268872b9816f90fd, 23f18e03dc49df91 |
| writeable | 0.6.3 | Unicode-3.0 | f367c1b8e1aa2624 |
| writeable | 0.6.4 | Unicode-3.0 | f367c1b8e1aa2624 |
| wyz | 0.5.1 | MIT | 411781fd38700f23 |
| x25519-dalek | 2.0.1 | BSD-3-Clause | bebc725b8cb1ba1e |
| x509-cert | 0.2.5 | Apache-2.0 OR MIT | a9040321c3712d8f, 90c503b61dee04e1 |
| xxhash-rust | 0.8.18 | BSL-1.0 | c9bff75738922193 |
| yoke | 0.8.3 | Unicode-3.0 | f367c1b8e1aa2624 |
| yoke-derive | 0.8.2 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerocopy | 0.8.55 | BSD-2-Clause OR Apache-2.0 OR MIT | 9d185ac6703c4b04, 83c1763356e822ad, 1a2f5c12ddc934d5 |
| zerocopy | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT | 1a2f5c12ddc934d5, 83c1763356e822ad, 9d185ac6703c4b04 |
| zerofrom | 0.1.8 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerofrom-derive | 0.1.7 | Unicode-3.0 | f367c1b8e1aa2624 |
| zeroize | 1.9.0 | Apache-2.0 OR MIT | cfc7749b96f63bd3, 8c7516d4b27b1e49 |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | cfc7749b96f63bd3, b8c6939380a400f5 |
| zerotrie | 0.2.4 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerotrie | 0.2.5 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerovec | 0.11.6 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerovec | 0.11.8 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerovec-derive | 0.11.3 | Unicode-3.0 | f367c1b8e1aa2624 |
| zerovec-derive | 0.11.6 | Unicode-3.0 | f367c1b8e1aa2624 |
| zlib-rs | 0.6.8 | Zlib | e72111c52b7d96eb |
| zmij | 1.0.23 | MIT | 23f18e03dc49df91 |
| zstd | 0.13.3 | MIT | 129e8edef29e9abc |
| zstd-safe | 7.2.4 | MIT OR Apache-2.0 | a77b7cfeaf911ed4, 0d542e0c8804e39a, 129e8edef29e9abc |
| zstd-sys | 2.0.16+zstd.1.5.7 | MIT/Apache-2.0 | a77b7cfeaf911ed4, 0d542e0c8804e39a, 48341f685c873040, 129e8edef29e9abc, f9c375a1be4a41f7, 7055266497633c90 |

## Missing evidence

Resolved rows with retained Text IDs have been removed from this list. The
remaining entries include optional, build-only and other-target source records;
this list alone does not identify components linked into a shipped binary.

- arti-rpcserver 0.46.0 (source unavailable)
- assert_cmd 2.2.2 (source unavailable)
- async-ctrlc 1.2.0 (source unavailable)
- async-fs 2.2.0 (source unavailable)
- aws-lc-rs 1.17.3 (source unavailable)
- aws-lc-sys 0.43.0 (source unavailable)
- base16ct 1.0.0 (source unavailable)
- bincode 1.3.3 (source unavailable)
- block2 0.6.2 (no license text in cached crate)
- console-api 0.9.0 (source unavailable)
- console-subscriber 0.5.0 (source unavailable)
- const-hex 1.19.1 (source unavailable)
- content_inspector 0.2.4 (source unavailable)
- critical-section 1.2.0 (source unavailable)
- crossbeam-deque 0.8.7 (source unavailable)
- crossbeam-epoch 0.9.20 (source unavailable)
- difflib 0.4.0 (source unavailable)
- dispatch2 0.3.1 (no license text in cached crate)
- dynasm 5.1.0 (no license text in cached crate)
- dynasmrt 5.1.0 (no license text in cached crate)
- enum-map 2.7.3 (source unavailable)
- enum-map-derive 0.17.0 (source unavailable)
- equix 0.7.1 (no license text in cached crate)
- evmap 11.0.0 (source unavailable)
- foreign-types 0.3.2 (source unavailable)
- foreign-types-shared 0.1.1 (source unavailable)
- futures-await-test 0.3.0 (no license text in cached crate)
- futures-await-test-macro 0.3.0 (no license text in cached crate)
- generator 0.8.9 (source unavailable)
- glob 0.3.4 (source unavailable)
- gloo-timers 0.3.0 (source unavailable)
- hashbag 0.1.13 (source unavailable)
- hashx 0.9.1 (no license text in cached crate)
- hdrhistogram 7.6.0 (source unavailable)
- hickory-proto 0.26.1 (source unavailable)
- hyper-timeout 0.5.2 (source unavailable)
- jni 0.22.4 (no license text in cached crate)
- jni-macros 0.22.4 (no license text in cached crate)
- jni-sys-macros 0.4.1 (no license text in cached crate)
- left-right 0.11.8 (source unavailable)
- loom 0.7.2 (source unavailable)
- maybenot 2.2.2 (source unavailable)
- metrics-exporter-prometheus 0.18.3 (source unavailable)
- metrics-util 0.20.4 (source unavailable)
- nom 8.0.0 (source unavailable)
- normalize-line-endings 0.3.0 (source unavailable)
- objc2 0.6.4 (no license text in cached crate)
- objc2-core-foundation 0.3.2 (no license text in cached crate)
- objc2-encode 4.1.0 (no license text in cached crate)
- objc2-io-kit 0.3.2 (no license text in cached crate)
- openssl 0.10.81 (source unavailable)
- openssl-macros 0.1.1 (source unavailable)
- openssl-src 300.6.1+3.6.3 (source unavailable)
- openssl-sys 0.9.117 (source unavailable)
- opentelemetry 0.32.0 (source unavailable)
- opentelemetry-appender-tracing 0.32.0 (source unavailable)
- opentelemetry-http 0.32.0 (source unavailable)
- opentelemetry-otlp 0.32.0 (source unavailable)
- opentelemetry-proto 0.32.0 (source unavailable)
- opentelemetry_sdk 0.32.1 (source unavailable)
- os_pipe 1.2.3 (source unavailable)
- otlp-file-exporter 0.1.0 (source unavailable)
- portable-atomic 1.14.0 (source unavailable)
- predicates 3.1.4 (source unavailable)
- predicates-core 1.0.10 (source unavailable)
- predicates-tree 1.0.13 (source unavailable)
- proptest 1.11.0 (source unavailable)
- prost 0.14.4 (source unavailable)
- prost-derive 0.14.4 (source unavailable)
- prost-types 0.14.4 (source unavailable)
- quanta 0.12.6 (source unavailable)
- r-efi 5.3.0 (no license text in cached crate)
- r-efi 6.0.0 (no license text in cached crate)
- rand_distr 0.5.1 (source unavailable)
- rand_xorshift 0.4.0 (source unavailable)
- rand_xoshiro 0.7.0 (source unavailable)
- rapidhash 4.5.1 (source unavailable)
- raw-cpuid 11.6.0 (source unavailable)
- rayon 1.12.0 (source unavailable)
- rayon-core 1.13.0 (source unavailable)
- rsqlite-vfs 0.1.1 (no license text in cached crate)
- sha256 1.6.0 (source unavailable)
- shlex 1.3.0 (source unavailable)
- similar 3.1.1 (source unavailable)
- sketches-ddsketch 0.3.1 (source unavailable)
- smol 2.0.2 (source unavailable)
- snapbox 1.2.2 (source unavailable)
- snapbox-macros 1.1.0 (source unavailable)
- socket2 0.5.10 (source unavailable)
- syslog-tracing 0.3.1 (source unavailable)
- termtree 0.5.1 (source unavailable)
- test-temp-dir 0.8.1 (no license text in cached crate)
- tiny-keccak 2.0.2 (source unavailable)
- tokio-stream 0.1.19 (source unavailable)
- tonic 0.14.6 (source unavailable)
- tonic-prost 0.14.6 (source unavailable)
- tor-cert-x509 0.46.0 (source unavailable)
- tor-geoip 0.46.0 (source unavailable)
- tor-geoip-db 0.1.0-pre2 (no license text in cached crate)
- tor-hsrproxy 0.46.0 (source unavailable)
- tor-ptmgr 0.46.0 (source unavailable)
- tor-relay-crypto 0.46.0 (source unavailable)
- tor-rpc-connect 0.46.0 (source unavailable)
- tor-rpcbase 0.46.0 (source unavailable)
- tracing-journald 0.3.2 (source unavailable)
- tracing-opentelemetry 0.33.0 (source unavailable)
- trycmd 1.2.1 (source unavailable)
- typetag 0.2.23 (source unavailable)
- typetag-impl 0.2.23 (source unavailable)
- unarray 0.1.4 (source unavailable)
- valuable 0.1.1 (no license text in cached crate)
- value-bag 1.13.2 (source unavailable)
- wait-timeout 0.2.1 (source unavailable)
- wasm-bindgen-futures 0.4.76 (source unavailable)
- web-sys 0.3.103 (source unavailable)
- winapi-i686-pc-windows-gnu 0.4.0 (no license text in cached crate)
- winapi-x86_64-pc-windows-gnu 0.4.0 (no license text in cached crate)
- windows-sys 0.45.0 (source unavailable)
- windows-targets 0.42.2 (source unavailable)
- windows_aarch64_gnullvm 0.42.2 (source unavailable)
- windows_aarch64_msvc 0.42.2 (source unavailable)
- windows_i686_gnu 0.42.2 (source unavailable)
- windows_i686_msvc 0.42.2 (source unavailable)
- windows_x86_64_gnu 0.42.2 (source unavailable)
- windows_x86_64_gnullvm 0.42.2 (source unavailable)
- windows_x86_64_msvc 0.42.2 (source unavailable)
- zerocopy-derive 0.8.55 (source unavailable)

Missing texts or source records must be resolved against the exact upstream
revision before distributing a binary containing those components. This inventory
does not certify existing binaries or replace target-specific distribution review.

Additional verified upstream MIT text: [arti, exact source revision](https://gitlab.torproject.org/tpo/core/arti/-/raw/a71097fdf7b141b56d1eb3709628ee38d232c9d1/LICENSE-MIT).
Matched using registry `.cargo_vcs_info.json`; the remaining records listed above
remain open for any future build that incorporates them.
