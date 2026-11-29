# NOVA Linux Lite

NOVA Linux Lite is a minimal Debian 13 live distribution project for older x86-64 laptops, initially targeting the Acer TravelMate B118-M / TMB311 with Intel Celeron N4120, 4 GB RAM, 64 GB eMMC and Intel UHD Graphics 600.

This project is being added alongside the existing NexCode project in this repository; it does not replace or rename the repository's current contents.

## Goals

- Minimal desktop and background services without removing essential hardware, security, networking or thermal services.
- Firefox as the only preinstalled general-purpose application.
- Lightweight LXQt desktop, Openbox, Debian kernel and Mesa graphics stack.
- zram and conservative power management for 4 GB systems.
- NOVA Boost for read-only hardware monitoring and reversible, supported gaming-mode settings.
- No unsupported CPU/GPU overclocking. The Celeron N4120 is locked; NOVA must not attempt multiplier, voltage, firmware or thermal-protection changes.

## Build

The ISO build is performed on a Debian 13 (trixie) amd64 host or by the GitHub Actions workflow. It requires root for live-build and several GB of free disk space.

```sh
sudo apt update
sudo apt install -y live-build debootstrap squashfs-tools xorriso git cargo rustc
sudo ./scripts/build-iso.sh
```

The workflow publishes the generated ISO as a downloadable Actions artifact. The first ISO is experimental and must be tested in a disposable UEFI virtual machine before attempting to boot it on physical hardware. Do not install it on a disk containing data you need to keep.

## Hardware limitations

NOVA can reduce software overhead and select performance modes exposed by the running kernel. It cannot make a locked Celeron N4120 overclockable or guarantee that modern demanding games will run. All performance claims must be backed by measurements on actual hardware.

## Status

Early development. A successful CI build is not the same as hardware certification. Wi-Fi, audio, suspend, battery life, game compatibility and installer behavior require real-device testing.

## License

GPL-3.0-or-later. See `LICENSE` when present in this project directory.
