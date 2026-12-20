# PocketCHIP Debian 13.7 archive

This is the unmodified PocketCHIP edition of **Debian GNU/Linux 13.7 (Trixie), armhf**, with the stock PocketHome launcher. It is not a Vitrallis build or a device backup.

## PocketCHIP-specific contents

- The CHIP kernel (`6.12.107+deb13-chip`, package `linux-image-chip 6.12.107-1.31`) and the Allwinner R8 CHIP device tree and overlays.
- PocketHome, Awesome/X11, and the stock greetd setup that starts the X11 session.
- Next Thing Co. board and PocketCHIP packages for battery and power, load status, first-run onboarding, desktop configuration, and hardware tests. The image also includes the CHIP package feed alongside Debian Trixie repositories.

## Archive

- File: `pocketchip-rootfs.tar.gz` (516,563,033 bytes; Git LFS).
- SHA-256: `1e516cade3085633f61697d69a5d95cb84a501d8b606247987db5837a53e19ef`
- Source: [Next Thing Co. x-chip-os os-2026.09.23-010738](https://github.com/nextthingco/x-chip-os/releases/tag/os-2026.09.23-010738)

This is a root filesystem archive, not a raw disk image. Use compatible PocketCHIP flash tooling. Flashing can erase internal storage; back up your files first. After installing, Debian can be brought up to the current Trixie point release with APT; the archived image itself remains 13.7.
