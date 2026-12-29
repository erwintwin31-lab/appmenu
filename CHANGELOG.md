# Changelog

Each official release takes its notes from its section here (`## <version>`),
followed by the list of commits. Pre-releases (`v<version>-pre.N`) lead up to
the version above them.

## 0.3.0

Save your app list and bring it back on a new install, clean up what is left
over, install Appmenu with pacman, and safer starting of files and packages.
v0.2.0 was published from an earlier build, so the package for Arch Linux and
the security fixes below reach a stable release with this version.

### Highlights

- **Save and restore the app list** (Linux): "Installed" → "Save app list"
  writes the names of all Flathub apps, repository and AUR packages to a file.
  "Restore list" shows what is missing on this computer and installs it after
  confirmation. Kernels, boot loader and base packages are left out; AUR
  packages are only listed. CLI: `backup`, `restore`.
- **Clean up** (Linux): finds Flatpak runtimes no app uses any more and
  orphaned packages, with sizes, and removes them after confirmation.
  CLI: `cleanup`.
- **Arch Linux and CachyOS package**: every release carries a `PKGBUILD`;
  `makepkg -si` installs `appmenu-bin` with pacman. CI builds and installs it
  in an Arch container, and starts the AppImage on Arch Linux too.
- **Safer Run files**: the content decides the type, not the name: a script
  named `.AppImage` is shown and run as a script, with its first lines and
  warnings. Installers (`.run`) and scripts over 2 MiB are checked too. Files
  that other users can change, also through a folder higher up, paths that are
  not valid UTF-8 and `.py`/`.pl` files without `#!` are not started.
- **pacman and AUR**: a failed pacman query (locked or broken database) is an
  error, not "nothing found" or "up to date". AUR installs get the same
  partial-upgrade check as repo installs, and the check fails closed.
  `repo/name` keeps its repository. A PKGBUILD over 256 KiB is refused instead
  of shown cut off. Protected packages are checked again right before removal.

### Other changes

- "Installed" has a filter for apps and packages.
- The app runs `sudo`, `pacman`, the AUR helper and the terminal only from
  fixed system folders, never through `PATH`.
- Flatpak errors are shown in the interface language.
- CLI: Ctrl+C stops a running program, time limits exit with 124 and
  cancelling with 130, as the help says. Failed WinGet, Scoop and Chocolatey
  steps exit with 1. With `--json`, output of started scripts and pacman goes
  to stderr, so stdout stays one JSON document. An unreachable Flathub is
  reported once instead of as "nothing found".
- CLI: `file-info` reports what `start` would do with the file.
- Releases: the weekly promotion takes the newest build of a version that has
  no official release yet, and the CI failure report shows the lines before
  the first error.

## 0.2.0

Appmenu is now a native app in pure Rust. The web interface (Tauri, WebView)
is gone; everything it could do moved over.

### Highlights

- **Native Rust app**: starts faster, needs no WebView. Smaller packages:
  AppImage 87 → 11 MB, .deb 14 → 8 MB, Windows setup 8 → 6 MB. The portable
  exe grew from 4 to 20 MB because it no longer relies on the system WebView2.
- **Real glass on KDE Plasma**: with a KWin blur effect (glass, Better Blur DX,
  Force Blur) the window is see-through and what lies behind it is blurred.
  Appmenu detects the effect, matches its corner radius and explains what to
  set up when the effect is missing or does not cover Appmenu.
- **AI Overview, local and checkable**: download the model inside Appmenu
  (Ollama), with a hardware check, a test run and a smaller alternative
  (Phi-4-mini). Follow-up questions; statements are checked against their
  sources and unsupported ones are marked. Tab in the store search asks the
  AI Overview. It only reads and advises; it never installs anything.
- **Rights & policies**: a new page shows the rights Appmenu runs with, which
  tools are available (Flatpak, Flathub, pacman, polkit, AUR helper) and the
  rules it always follows.
- **Tested packages**: `appmenu --check` checks an installation without
  opening a window (backend, bundled `appmenu-cli`, icon, KDE blur). CI
  installs and starts every package before it is published: .deb, AppImage,
  silent Windows setup and uninstall, portable exe.

### Store and installing

- Flathub screenshots on the detail page; original links (Flathub page,
  homepage); more facts for AUR (maintainer, votes, popularity) and repository
  packages (size, packager, build date); an end-of-life note.
- AUR: its own confirmation before building, and a PKGBUILD card with
  translated warnings (for example skipped checksums) and the full PKGBUILD.
- Flathub: risk, license and the riskiest permissions before installing;
  "Install" stays disabled until they are confirmed. After installing,
  "Open {app}" starts it, and Appmenu checks that the app is really there.
- No partial upgrades: with pending system updates a single repository install
  is refused and the system update is offered instead.
- Run files: AppImages and scripts can be started again, with a safety warning
  and an automatic `chmod +x`. "Local files" opens the file check (type,
  SHA-256, warnings).

### Interface

- Five navigation styles (sidebar, rail, bar, bottom, dock), density, corners,
  accent colour and opacity; layout export and import.
- The dock works fully with the keyboard. The sidebar scrolls in small windows
  while settings and shortcuts stay at the bottom.
- English, German and French throughout, including backend messages; German
  and French texts were proofread.

### Windows

- The setup installs for the current user only, without administrator rights.
- WinGet: versions are found with translated table headers, wide characters
  count as two columns, finished jobs are cleaned up.

### Fixes

- Ten fixes from a code review: hangs, time limits, search races, performance.
- Late category answers are dropped instead of showing the wrong category.
- Time-limit and cancel messages are translated.

### Browser demo

- Opens with a preview of the new Rust app; the old web interface stays one
  click away for comparison. A tour on the first visit, simulated AI answers
  and an optional local AI test in the browser (with a consent page).

## 0.1.0

First official release (11 December 2026): the Tauri desktop app with a web
interface, `appmenu-cli`, and a native beta.
