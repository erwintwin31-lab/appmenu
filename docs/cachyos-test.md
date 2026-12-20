# Test on real CachyOS hardware

Roadmap #100, point F (from #88). Everything here has passed in CI, in an Arch chroot or in the browser demo, but not yet on a real CachyOS desktop. This list covers exactly what only real hardware can show. Point 7 also needs a real model: CI cannot test the answers. Tick it off in #100 or in a new issue; put errors there with a screenshot and the output of `appmenu-cli pkg status`.

## Preparation

```bash
sudo pacman -S --needed flatpak xdotool archlinux-appstream-data
(cd cli && cargo build --release)
(cd native && cargo build --release)
```

Note: KDE (Plasma, Wayland), GPU, the AUR helper (`paru` or `yay`) and the terminal in use.

## 0. Packages (#235)

- [ ] The AppImage from the newest pre-release starts after `chmod +x`; the window and the taskbar show the Appmenu icon, KDE groups it as "Appmenu"
- [ ] The "CLI" button in its header opens a terminal with `appmenu-cli`
- [ ] The `PKGBUILD` of the same release, in an empty folder: `makepkg -si` installs `appmenu-bin`; Appmenu appears in the KDE menu with its icon; `appmenu --check` shows `/usr/bin/appmenu-cli`; `sudo pacman -R appmenu-bin` removes it again
- [ ] `./Appmenu_<version>_amd64.AppImage --check` prints only `ok` lines; on KDE with a blur effect the `kde blur` line names the effect and whether it covers Appmenu (include this output in bug reports)

## 1. Repo installation via polkit (desktop app)

- [ ] Store → search for `tree` → open the repo hit → Install: the **KDE polkit dialog** appears and asks for the password, there is no terminal prompt
- [ ] Cancel the dialog: the app shows an error or a cancellation, and `pacman -Q tree` finds nothing
- [ ] Confirm the dialog: the progress bar runs, then "Done"
- [ ] Remove `tree` again: the polkit dialog appears again, `pacman -Q tree` finds nothing afterwards
- [ ] Open the detail page of `linux-cachyos`: there is no "Remove" button (protected)
- [ ] With pending updates (`checkupdates` shows something): the install is refused and the system update is offered instead (no partial update)

## 2. Terminal detection (AUR, system update)

Supported: `konsole`, `gnome-terminal`, `ptyxis`, `kgx`, `alacritty`, `kitty`, `foot`, `xterm`, `x-terminal-emulator`.

- [ ] Enable AUR in the store → open an AUR package → Install: **your** terminal opens with `paru -S …` (or `yay`), and the PKGBUILD was shown before
- [ ] Updates → system update: the terminal opens with `paru -Syu` (or `sudo pacman -Syu`)
- [ ] System status: without Flathub for your user (`flatpak remote-delete --user flathub`), opening the store shows "Setting up Flathub for your account …" and then loads apps. Without Flatpak, a banner offers "Install Flatpak" (terminal with `pacman -S flatpak`). Started with `sudo`, the store shows the root warning and refuses installs
- [ ] Installing Flathub apps shows risk, license ("Proprietary · …" in orange) and up to 4 riskier permissions per app; "Install" stays disabled until the data has loaded and "I have checked the permissions and licenses." is ticked
- [ ] After installing a single Flathub app, the finished dialog offers "Open {name}"; it closes the dialog and starts the app
- [ ] "Install in terminal" on an AUR package first opens "Build … from the AUR?" with the PKGBUILD notes; "Open terminal" stays disabled until "I have read the PKGBUILD …" is ticked; "Show PKGBUILD" closes the dialog and expands the PKGBUILD on the detail page
- [ ] Open an AUR package (e.g. one with `sha256sums=('SKIP')`) → below the dependencies a "PKGBUILD" card shows the notes in the interface language (EN/DE/FR) and "Show PKGBUILD" expands the full text; with the network off the card shows "The PKGBUILD could not be loaded: …"
- [ ] A Flathub app with screenshots (e.g. GIMP) shows them in a sideways strip above the description; going back and opening another app shows only its own screenshots
- [ ] Detail pages: Flathub apps show "Original links" (Flathub page, homepage, …); a click opens your browser and shows "Opened the link in your browser." AUR packages show maintainer (or "Orphaned"), votes, popularity, build dependencies and the AUR page link; repo packages show installed size, packager and build date
- [ ] Optional: with a terminal that is not in the list, the app shows an understandable error

## 3. Same app from several sources (new, A3)

- [ ] Search for `gimp` with "All": **one** card "GNU Image Manipulation Program", underneath "Also in extra"; `gimp-devel` (cachyos) stays separate
- [ ] Filter "Repos": `gimp` appears on its own again
- [ ] Detail page of GIMP: the "Also available from" panel leads to the repo package
- [ ] Firefox installed from the repo: the card shows the repo package first and Flathub under "Also in"
- [ ] CLI: `appmenu-cli search --all gimp` shows `auch: extra/gimp`
- [ ] The same search shows "Also in extra" on the card

## 4. Shared categories (new, B2)

- [ ] Store → "Graphics" chip → "All apps in this category": the eyebrow says "Category · all sources", with Flathub apps **and** repo packages (GIMP, Krita, Gwenview …), and the note "Matched via the Arch AppStream catalog"
- [ ] Without `archlinux-appstream-data` (remove it temporarily): the same page falls back to pacman groups, with the note about it
- [ ] With AUR enabled: AUR packages with the keyword appear as well
- [ ] Detail page of the repo package `krita`: the "Graphics" chip leads to the shared category page
- [ ] CLI: `appmenu-cli pkg category Graphics` lists repo packages, and `--aur` adds AUR packages
- [ ] The category page shows repo packages and the note

## 4b. KDE glass (#241)

Needs a KWin effect that blurs other windows: `glass`, Better Blur DX or Force Blur (the built-in "Blur" only blurs windows that ask for it).

- [ ] With the effect on and covering Appmenu: Settings → Design shows "Blur behind the window (KDE)" switched on and names the effect; the window is see-through and the desktop behind it is blurred. Lower "Opacity" shows more of it
- [ ] The window's corners match the effect's corner radius; there is no dark shadow inside the window
- [ ] Switching it off makes the window opaque at once; after a restart it stays off
- [ ] Effect in whitelist mode without `appmenu` in its window list: the hint "… does not cover Appmenu …" appears and the window is opaque
- [ ] Theme Black: the window stays opaque, with the hint to choose a glass theme

## 5. Animations (new, E)

- [ ] Page changes fade in, cards appear one after another, cards lift slightly on hover
- [ ] Selecting a card (checkbox) does **not** replay the page animation
- [ ] Settings → Layout → "Animations" off: everything appears immediately, spinners keep turning
- [ ] Check whether KDE system settings → animation speed "Instant" reaches the app as reduced motion (via the GTK setting `gtk-enable-animations`): then everything should appear immediately even without the switch in Appmenu

## 6. Measurement (D2)

```bash
# The old WebView app: an AppImage from a pre-release before the switch (#235)
scripts/measure-ui.sh ./Appmenu_0.1.0_amd64-webview.AppImage native/target/release/appmenu 5 10
```

- [ ] Add the table to `docs/native-vs-tauri.md` under "Results (CachyOS)", with CPU/GPU and the Plasma version

## 7. AI Overview with a local model (new, #201–#206)

Needs Ollama (`sudo pacman -S ollama`, or `ollama-rocm` / `ollama-cuda` for the GPU, then `systemctl start ollama`). Start without any model installed (`ollama list` is empty).

To click through every state first without a real model, stop Ollama and run `python3 scripts/fake-ollama.py --models qwen3:0.6b`. It answers like Ollama on the same port. Downloads take 12 s (`--pull-seconds`) and can fail on purpose (`--fail-pull qwen3:4b`). Each answer has one backed statement per source, one statement that gets dropped and one passage that gets rejected. It shows the interface, not answer quality.

- [ ] AI Overview, "Suggestion for this PC": the button "Download qwen3:1.7b (about 1.4 GB)" appears; clicking it first asks with the size, nothing loads before you confirm
- [ ] Confirm: the progress bar shows percent and MB; afterwards "qwen3:1.7b is installed", the model list reloads and `ollama list` shows the model
- [ ] Start another download and press Cancel: the message says it stopped; starting again continues from where it stopped instead of starting over
- [ ] Stop Ollama (`systemctl stop ollama`): there is no download button, and a question shows the store hits without AI
- [ ] Ask "image editor for photos": bold statements, each with the quoted passage and source below it; clicking one opens the app. A note counts dropped statements, if any
- [ ] Check two or three statements against the app's store description: each one says only what the quoted passage says
- [ ] Ask a follow-up ("which one is free?"): the first round stays visible, the field says "Follow-up about …", the answer again only cites the first question's apps. "New conversation" clears everything
- [ ] "Check my hardware" lists CPU threads, RAM and each graphics adapter with its VRAM; on a strong device the optional larger model appears with its own download button
- [ ] "Test …" shows "… answered in n s" for an installed model; without the recommended model it tests the first installed one
- [ ] CLI: `appmenu-cli ai pull qwen3:0.6b` shows progress, Ctrl+C stops it; `appmenu-cli ai pull llama3:70b` is refused

## 8. General

- [ ] Flathub install, start and removal work as before (user scope)
- [ ] Light/dark and all four themes look right in the real window
- [ ] Interface in EN/DE/FR: no German texts left in the English interface
- [ ] Updates with more than 300 pending packages (or an old snapshot): the list ends with "… and n more. The system update installs all of them." instead of slowing the window down
- [ ] Installing a repo package with pending updates shows "Update the system first" instead of installing
