# EleksWFD2 macOS Monitor

`em-sysmon-rs` exists for one reason: the official `EleksWFD Tool` is Windows-only, but I wanted the same kind of system information reporting from macOS.

This project runs on macOS, discovers `EleksWFD2` devices on the local network, collects local CPU/GPU/memory metrics, and pushes them to the device.

## Why This Project Exists

The official EleksMaker workflow for showing system information on the device is centered around the Windows-only `EleksWFD Tool`.

If your main machine is a Mac, that is a problem.

This project fills that gap by providing a macOS-native background service that reports system information to `EleksWFD2` over the network.

## Prerequisites

Before using this project, make sure these conditions are met:

1. You are using `EleksWFD2`
2. The device has already been configured with the official Wi-Fi setup flow
3. Your Mac and the `EleksWFD2` are on the same local network
4. You have a Rust toolchain installed
5. You have `just` installed if you want to use the helper commands in `justfile`

## How To Use

Run directly:

```bash
cargo run --release
```

Or with explicit options:

```bash
cargo run --release -- --bind-addr 0.0.0.0:8765 --interval 3 --reconnect-delay 5 --timeout 60
```

CLI flags:

1. `--bind-addr`
Listen address for device advertisements. Default: `0.0.0.0:8765`

2. `--interval`
Sampling interval in seconds. Default: `3`

3. `--reconnect-delay`
Delay before retrying a failed device connection. Default: `5`

4. `--timeout`
How long to keep a silent device before removing it. Default: `60`

Set log level with `RUST_LOG` when needed:

```bash
RUST_LOG=debug cargo run --release
```

## Using The Justfile

Common development commands:

```bash
just build
just fmt
just check
just clippy
just verify
```

## Run As A macOS Service

The repo includes `just` recipes for installing a user-level `launchd` service named `xyz.mufanc.em.sysmon`.

Install and start the service:

```bash
just install-service
```

Other useful commands:

```bash
just restart-service
just stop-service
just uninstall-service
just service-status
just service-logs
just paths
```

Installed paths:

1. Binary: `~/Library/Application Support/em-sysmon-rs/bin/em-sysmon-rs`
2. Plist: `~/Library/LaunchAgents/xyz.mufanc.em.sysmon.plist`
