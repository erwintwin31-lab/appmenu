# Appmenu

A modular Swiss-army-knife desktop app for finding software, reviewing downloads and making everyday tasks easier. Built with Tauri 2, Rust and a web-based interface.

[Try the live demo](https://erwintwin31-lab.github.io/appmenu/) · [Downloads](https://github.com/erwintwin31-lab/appmenu/releases) · [Contributing](CONTRIBUTING.md)

> Early development: builds are experimental. The browser demo uses simulated data and does not install software.

## Features

- Linux: a Flathub app store with start page, categories, search, screenshots, permissions with a risk rating, licenses and links. Apps install for your own account only (`flatpak --user`), never with sudo.
- Arch / CachyOS: the same search also finds packages from your pacman repositories (`core`, `extra`, `multilib`, `cachyos*`), with source badges and a filter (All / Flathub / Repos / AUR). Repository installs run `pacman -S --needed` through polkit after a confirmation and are refused while updates are pending (no partial upgrades); kernel, base system and package manager are never removed. The AUR is opt-in: Appmenu shows the PKGBUILD with notes and builds only visibly in a terminal through `paru` or `yay`.
- Tags: Flathub categories and subcategories, pacman groups and AUR keywords are clickable and open a page with every app that carries the tag.
- Find Windows apps through winget, select multiple programs and review package details before installation. Scoop (per user, no admin rights) and optional Chocolatey (system-wide, every change through a visible UAC prompt) appear next to the winget results, with their own page for installed packages and updates; Chocolatey is off until you enable it under Settings → System.
- Install for your own account using `--scope user`, when supported by the package. No attempt to bypass administrator requirements or device policies.
- Inspect local EXE/MSI files: SHA-256 checksums, suspicious double extensions and internet-origin marks. These checks are not a malware verdict.
- View session permissions and available actions. Personalize the interface with themes, accent colors, light/dark mode and layout options.
- AI Overview (experimental, local only): ask about apps in plain words. Appmenu searches the store itself and gives the top results' descriptions to a model in your local [Ollama](https://ollama.com); the model may only quote those texts, and Appmenu shows a quotation only after finding it word for word in its source. The claims themselves are not checked. Without Ollama you still get the matching store results. The follow-up chat in the search view is still a simulated preview.

## Preview

Explore the interface in the [interactive demo](https://erwintwin31-lab.github.io/appmenu/). Demo content is simulated, not evidence of working native integrations.

The [local AI preview](https://erwintwin31-lab.github.io/appmenu/local-ai.html) requires a compatible WebGPU browser and downloads runtime/model files after consent. It has no cloud-inference fallback, does not retrieve live sources and may produce incorrect answers. See [limitations and testing notes](docs/local-ai-demo.md).

## Install

### Windows

1. Open [Releases](https://github.com/erwintwin31-lab/appmenu/releases) and select a Windows setup `.exe` from the desired release or prerelease.
2. Run the installer normally and follow the wizard. It is configured to install for the current user.
3. Launch Appmenu from the Start menu. Software search and installation require winget (App Installer).

Not every package supports per-user installation. Device policies can also block Appmenu or an installer; Appmenu does not bypass these restrictions.

### Linux

Experimental AppImage and `.deb` builds are provided when published in Releases. On Linux, Appmenu uses Flatpak with Flathub instead of winget. Install `flatpak` with your distribution's package manager (for example `sudo pacman -S flatpak` or `sudo apt install flatpak`); Appmenu can add the Flathub source for your account after confirmation. macOS is not currently a supported build target.

Appmenu does not redistribute apps. It asks your local Flatpak to download them directly from Flathub, and each app's own license applies. App names, icons and trademarks belong to their respective owners.

### Command line (`appmenu-cli`)

A standalone CLI without a GUI runtime offers the same store functions with fewer resources. Without a subcommand it opens an interactive menu; `--json` prints one JSON document for scripts.

```sh
appmenu-cli browse popular          # start page (also: trending, Game, Graphics, ...)
appmenu-cli search krita            # Flathub search
appmenu-cli search --all gimp       # Flathub + repos (--aur: + AUR), same app merged into one entry
appmenu-cli detail org.kde.krita    # license, permissions with risk, links
appmenu-cli install org.kde.krita   # plan + confirmation, user installation only
appmenu-cli list                    # installed apps (system-wide apps read-only)
appmenu-cli updates                 # available updates
appmenu-cli update --all
appmenu-cli launch org.kde.krita
appmenu-cli remove org.kde.krita
appmenu-cli setup                   # add Flathub for your account
appmenu-cli tag Graphics/2DGraphics  # every Flathub app with this tag
appmenu-cli pkg search gimp --aur    # pacman repositories (+ AUR, opt-in)
appmenu-cli pkg detail spotify --aur --pkgbuild
appmenu-cli pkg install gimp         # sudo pacman -S --needed, after confirmation
appmenu-cli pkg group kde-applications
appmenu-cli pkg category Graphics    # repo packages of a shared category (AppStream catalog, else pacman groups)
appmenu-cli pkg updates              # checkupdates + AUR helper
appmenu-cli pkg upgrade              # full system update (paru -Syu or sudo pacman -Syu)
appmenu-cli ai overview "image editor for photos"   # AI Overview with your local Ollama
appmenu-cli ai recommend             # model suggestion from the free memory it detects
```

On Windows the CLI works like a small alternative to the Microsoft Store, modelled on UniGetUI, with three sources:

```sh
appmenu-cli browse browser           # WinGet start page and categories (popular, development, games, ...)
appmenu-cli search firefox           # official winget source
appmenu-cli detail Mozilla.Firefox   # publisher, license, tags from the winget-pkgs manifest
appmenu-cli install Mozilla.Firefox  # per-user installer only, after confirmation
appmenu-cli list                     # installed WinGet apps; `updates`, `update --all`, `remove <id>`
appmenu-cli scoop search ripgrep     # Scoop: per user, never needs admin rights
appmenu-cli scoop install main/ripgrep
appmenu-cli scoop updates            # also: list, remove, update --all, refresh, status
appmenu-cli choco search vlc         # optional Chocolatey; changes only via a visible UAC prompt
```

Side effects always need a confirmation (`JA` in the terminal or `--yes`); the CLI never runs arbitrary shell commands. Only `pkg install/remove/upgrade` call `sudo pacman` (or the AUR helper) visibly in your terminal, and only Chocolatey changes ask Windows for admin rights through UAC, so you see every prompt. Appmenu itself always runs without elevation.

### Build from source

Install Node.js/npm, Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform, then run:

```sh
git clone https://github.com/erwintwin31-lab/appmenu.git
cd appmenu
npm ci
npm run check
npm test
npm run dev
```

Use `npm run build` to package the app. Existing GitHub Actions workflows also handle builds and generated assets; native packaging still needs to be tested on each target platform.

### Native beta (pure Rust, no WebView)

`native/` contains an early beta that rebuilds the Appmenu design 1:1 in Rust with [iced](https://iced.rs): the same themes (Glass, Black, Midnight, Frosted Blue, light/dark, accent colours), the Store as the start page, the AI Overview tab and animated page and navigation transitions. It talks to the same backend as the CLI, so the Linux store uses real Flathub, pacman and optional AUR data. On Windows it uses WinGet and Scoop (per user, no admin rights) and, after opting in under Settings, Chocolatey (system-wide, every change asks for UAC); search, store sections, details, install, remove, Installed and Updates work across all three sources.

```sh
cargo run --release --manifest-path native/Cargo.toml
```

The beta is untested on real hardware and stores its settings separately from the web version. CI builds it for Linux and Windows (`Native beta` workflow artifacts).

Release builds of the app bundle the beta. Under Settings → System, the switch "Native interface (beta)" turns it on after a beta warning; Appmenu then starts with the native interface. To go back, turn the switch off in the native settings or start `appmenu --web`. Debug builds only contain an empty placeholder, so the switch shows "Not included in this build".

## Recent updates

Added automatically after each pull request is merged into `main`.

<!-- recent-updates:start -->
_No entries yet._
<!-- recent-updates:end -->

## Roadmap

Planned work, not a list of completed features:

- AI Overview: model download from within Appmenu, a real follow-up chat, and checking claims rather than only quotations.
- Expand Linux software sources and installation backends.
- Improve localization, accessibility and real-device testing.
- Add more focused quality-of-life modules while keeping the interface lightweight.

Found a bug or have an idea? Open an [issue](https://github.com/erwintwin31-lab/appmenu/issues). For security concerns, see [SECURITY.md](SECURITY.md).
