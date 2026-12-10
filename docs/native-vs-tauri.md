# Native beta vs. Tauri app: measurement

Roadmap #100, point D: "Measure RAM/CPU/start time against the Tauri version, then decide."

## How it was measured

`scripts/measure-ui.sh <tauri-binary> <native-binary> [runs] [idle-seconds]`

- **Time to first window:** from process start until a visible X11 window of the process exists (`xdotool`). This is when the window appears, not when the store has finished loading.
- **Memory:** PSS summed over the whole process tree. The Tauri WebView runs in separate WebKit processes (`WebKitWebProcess`, `WebKitNetworkProcess`), so the main process alone would undercount it.
- **CPU:** user and system time of the process tree, once for the start plus 10 s idle, once for the 10 s idle phase alone.
- Median of 5 runs, after one warm-up start for the disk cache.

Both apps were release builds of `main` at `0ddcc71` (`npx tauri build --no-bundle` and `cargo build --release` in `native/`).

## Results (cloud container, no GPU)

Ubuntu 24.04 container, 4 vCPU, Xvfb 1440×900, **no GPU**: OpenGL and Vulkan are software only (llvmpipe/lavapipe). Flathub was not reachable from the container, so both apps showed the store with an error instead of app cards.

### WebKit with its default (accelerated) compositing

| | Tauri app | Native beta |
|---|---:|---:|
| Time to first window | 87 ms | 102 ms |
| Memory (PSS, process tree) | 441 MiB | 153 MiB |
| CPU time, start + 10 s idle | 12 210 ms | 340 ms |
| CPU time, 10 s idle only | 9 890 ms | 0 ms |
| Binary size | 5 MiB (plus system WebKitGTK) | 22 MiB (no WebView needed) |

Without a GPU, `WebKitWebProcess` composites with software OpenGL and keeps about one core busy even when nothing changes on screen. **This is an artifact of the container.** With a real GPU the compositing runs on the GPU, so these Tauri CPU numbers say little about a desktop.

### WebKit compositing off (`WEBKIT_DISABLE_COMPOSITING_MODE=1`)

| | Tauri app | Native beta |
|---|---:|---:|
| Time to first window | 85 ms | 104 ms |
| Memory (PSS, process tree) | 228 MiB | 152 MiB |
| CPU time, start + 10 s idle | 1 130 ms | 350 ms |
| CPU time, 10 s idle only | 320 ms | 0 ms |

This is the fairer comparison without a GPU.

## What the numbers say

- **Start:** a draw. Both open a window in about 0.1 s. The store content comes from Flathub in both apps, so network time dominates what the user sees.
- **Memory:** the native beta needs about a third less (152 vs. 228 MiB), and much less than Tauri with software compositing (441 MiB). The WebView processes are the difference.
- **Idle CPU:** the native beta sleeps completely (0 ms in 10 s). The Tauri app still wakes up about 3 % of one core even without compositing. A likely cause is timers in the web interface, such as the 110 ms placeholder timer in `glass-ui.js`.
- **Size:** the Tauri binary is smaller, but it needs the WebKitGTK libraries of the system. The native binary brings everything with it.

## Recommendation

On resources the native beta is ahead, with no drawback at start. Whether it covers everything the Tauri app does has not been checked here. Suggested order:

1. Run the same script on real CachyOS hardware (KDE, with a GPU). See the test plan in `docs/cachyos-test.md`. Only then are the Tauri CPU numbers meaningful.
2. Compare features of both apps.
3. If both results match, make the native beta the main Linux interface and keep the Tauri app as long as the native beta lacks features.

The decision is the maintainer's. This document only supplies the numbers.

## Reproduce

```bash
npx tauri build --no-bundle
(cd native && cargo build --release)
xvfb-run -a scripts/measure-ui.sh src-tauri/target/release/appmenu native/target/release/appmenu-native 5 10
```

On a desktop session, run it without `xvfb-run`; it needs `xdotool` and an X11 or XWayland display.
