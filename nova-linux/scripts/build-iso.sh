#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BUILD="$ROOT/live-build"
[ "$(id -u)" -eq 0 ] || { echo "Run with sudo on Debian 13 amd64." >&2; exit 1; }
[ "$(dpkg --print-architecture)" = amd64 ] || { echo "Only amd64 is configured for this first build." >&2; exit 1; }
for tool in lb cargo xorriso debootstrap mksquashfs; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Missing build tool: $tool" >&2; exit 1; }
done
grep -q 'VERSION_CODENAME=trixie' /etc/os-release || { echo "Build host must be Debian 13 (trixie)." >&2; exit 1; }
mkdir -p "$BUILD/config/includes.chroot/usr/local/bin"
cargo build --manifest-path "$ROOT/Cargo.toml" --release
install -m 0755 "$ROOT/target/release/nova-boost" "$BUILD/config/includes.chroot/usr/local/bin/nova-boost"
cd "$BUILD"
lb config --distribution trixie --architecture amd64 --archive-areas "main contrib non-free non-free-firmware" --binary-image iso-hybrid --bootloaders "grub-efi syslinux" --debian-installer live --bootappend-live "boot=live components username=nova hostname=nova" --iso-application "NOVA Linux Lite" --iso-publisher "NOVA Linux contributors" --iso-volume "NOVA_LITE_0_1"
lb build
ISO=$(find "$BUILD" -maxdepth 1 -type f -name '*.iso' -print -quit)
[ -n "$ISO" ] || { echo "live-build completed without an ISO artifact." >&2; exit 1; }
xorriso -indev "$ISO" -report_el_torito plain
printf 'Built ISO: %s\n' "$ISO"
