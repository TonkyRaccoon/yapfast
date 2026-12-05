<p align="center">
  <img src="assets/icons/app/icon.png" width="96" height="96" alt="Yap Energy logo">
</p>

<h1 align="center">Yap Energy</h1>

<p align="center">
  <a href="https://github.com/TonkyRaccoon/yapfast/releases/latest"><img src="https://img.shields.io/github/v/release/TonkyRaccoon/yapfast?include_prereleases&label=release&color=f0b232" alt="Latest release"></a>
  <a href="#get-started"><img src="https://img.shields.io/badge/Windows%20%7C%20Linux-0078D4" alt="Windows and Linux"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/TonkyRaccoon/yapfast?color=blue" alt="License: GPL 3.0"></a>
</p>

<p align="center">
  <b>A lightweight native Discord client without the web browser.</b><br>
  About 30 MB of RAM idle, where Discord's Electron app takes ~720 MB (<a href="#measured-against-discord">measured as Vesktop</a>).
</p>

<p align="center">
  Native app written in Rust · Voice, video and screen sharing · Privacy-first uploads, fast profile loading &amp; full server folders
</p>

<p align="center">
  <a href="#windows-10-and-11"><b>Download for Windows (.exe)</b></a>
  &nbsp;·&nbsp;
  <a href="#linux"><b>Download for Linux (AppImage / Arch)</b></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/TonkyRaccoon/yapfast/releases"><b>All Releases</b></a>
</p>

<p align="center">
  <img src="assets/images/yapfast.png" alt="Application interface showing a group DM, with the server list on the left, the conversation in the middle and its members on the right"><br>
  <sub>Local preview view using synthetic sample conversations.</sub>
</p>

## Why Yap Energy?

Discord's official desktop client bundles Chromium to render Discord's web app,
consuming ~720 MB of RAM while idle. **Yap Energy** talks directly to Discord's API
and renders its own native interface with [iced](https://iced.rs), keeping idle
memory around ~30 MB and opening in fractions of a second from its saved local snapshot.

Built in Rust on top of the open-source [yapfast](https://github.com/yapfast/yapfast) core,
Yap Energy adds privacy-oriented file handling, smarter profile & avatar loading,
split disk caching, and complete server folder creation and management.

## Measured against Discord

<table>
  <tr><th></th><th>Vesktop memory</th><th>Yap Energy memory</th><th>Vesktop CPU</th><th>Yap Energy CPU</th></tr>
  <tr><td>Idle</td><td>724 MB</td><td>30 MB (−96%)</td><td>0.11%</td><td>0.015% (−86%)</td></tr>
  <tr><td>Image-heavy channel</td><td>706 MB</td><td>41 MB (−94%)</td><td>0.17%</td><td>0.008% (−95%)</td></tr>
  <tr><td>In a call</td><td>888 MB</td><td>44 MB (−95%)</td><td>0.46%</td><td>0.33% (−28%)</td></tr>
  <tr><td>Sharing your screen¹</td><td>1,013 MB</td><td>113 MB (−89%)</td><td>2.15%</td><td>1.1% (−48%)</td></tr>
  <tr><th></th><th colspan="2">Discord</th><th colspan="2">Yap Energy</th></tr>
  <tr><td>Opening the app²</td><td colspan="2" align="center">8 s</td><td colspan="2" align="center">0.22 s (36× faster)</td></tr>
</table>

<details>
<summary><b>About these numbers</b></summary>

<br>

Vesktop runs the official Discord web app inside Electron with Vencord on top, so
its numbers represent Discord's browser-based footprint. CPU counts the entire processor as 100%.

¹ Sharing a 1920×1080 monitor at 30 FPS while in a voice call using hardware H264 encoding (NVIDIA RTX 3090). Software x264 encoding uses ~2.5% CPU.

² Time from launch to readable messages on Windows, rendering saved cached history immediately while syncing live events in the background.

</details>

## Features

### Yap Energy Privacy & Performance Upgrades

- **Faster, resilient avatars and profiles**:
  - Prioritized profile loading queues and non-blocking background avatar/banner prefetching so visible conversation lists and member panels populate quickly.
  - Expanded in-memory CDN picture cache and 128-profile LRU, plus automatic retries on transient HTTP failures.
  - One-click **Retry** controls in profile headers, popouts, avatars, and failed attachment previews (**Retry preview**).
- **Privacy-focused file uploads & image prep** (**Settings → Messages**):
  - **Randomize uploaded file names**: automatically replaces file names with random 12-character hex IDs while keeping the original extension, plus inline **Rename** and **Randomize filename** buttons on every staged attachment tile.
  - **Strip EXIF and metadata from uploaded images** (enabled by default): losslessly strips EXIF, XMP, IPTC, and embedded text metadata from PNG, JPEG, and WebP images before uploading.
  - **Compress oversized images before uploading**: automatically resizes and re-encodes static PNG, JPEG, and WebP images that exceed the room's upload size limit.
- **Split, configurable disk cache** (**Settings → Advanced → DISK CACHE**):
  - Separates avatars and profile icons (`discord-pictures/`) from heavy stickers and profile effects (`discord-cosmetics/`) so cosmetics never evict profile pictures.
  - Configurable **Picture cache size limit** (16–512 MB) and one-click **Clear cache**.
- **Complete server folder management**:
  - Create folders via drag-and-drop or **Create folder** in any server's right-click menu.
  - Reorganize servers via drag-and-drop, **Move to folder**, or **Remove from folder**.
  - Rename folders and pick from 18 color swatches (while preserving custom hex colors) in **Folder settings**, or unpack everything anytime with **Dissolve folder**.

### Favorites

Discord's saved Favorites appear behind the star in the server rail, with their
categories and order. Right-click a channel, DM or group DM to add or remove it;
changes sync with your Discord account. See [Favorites](docs/discord/favorites.md).

### The GIF picker

Favorites are stored locally as lightweight clips, so the picker opens immediately
without waiting on external network fetches.

<img src="assets/images/features/gif-picker.webp" alt="The GIF picker opening on favorites over #general, and sending one to the channel.">

### Voice, cameras and Go Live

Voice channels and DM calls with mute, deafen, per-user volume, noise suppression
(RNNoise + DeepFilterNet), echo removal, adjustable voice gates, and global push-to-talk /
mute keybinds ([keybinds](docs/keybinds.md)). Go Live screen sharing (hardware or software
encoding), multi-stream watching, cameras, and soundboard playback all run natively while you
browse other channels.

<img src="assets/images/features/voice.webp" alt="A voice channel grid with cameras and focused stream.">

### Forums and polls

Browse forum posts as cards with tags, previews, top reactions and search, read posts
side-by-side, and create or vote in polls with live results.

<img src="assets/images/features/forum.webp" alt="Forum posts displayed as cards alongside an open thread.">

<p align="center">
  <img src="assets/images/features/poll.webp" width="640" alt="Interactive poll card with live votes.">
</p>

### Themes

Twenty-one built-in themes (including Catppuccin, Solarized, Tokyo Night, and Bonfire),
installable theme packs, and a live theme creator previewing colors as you edit.

<img src="assets/images/features/themes.webp" alt="Channel rendered across ten built-in themes.">

### Games & Rich Presence

Automatic game detection across native, Steam, and Wine processes plus Rich Presence
cards and Spotify listening status via your linked account (**Settings → Game activity**).

<p align="center">
  <img src="assets/images/features/playing.webp" width="260" alt="Profile card displaying active game Rich Presence.">
</p>

### Running a server

Server Settings (roles, emoji, stickers, bans, audit log, etc.), channel permission overrides,
channel & category creation, invites, moderation (timeout, kick, ban, voice move/mute/deafen),
per-server profile editing, scheduled events, and full server folder controls.

<p align="center">
  <img src="assets/images/features/server-settings.webp" width="640" alt="Server Settings role editor.">
</p>

### Everything else

- **Servers, folders, channels, DMs & group DMs**, with live member lists, pinning, muting, and message requests.
- **Messages** with Markdown, replies, editing, reactions, pins, forwarding, spoilers, Markdown embeds, custom emoji, stickers, voice message playback, slash commands (`/`) with autocomplete, and bot buttons/modals/dropdowns.
- **Threads**, **Server Search** with Discord filters, **Channel Pins**, and **Unreads / Mentions Inbox**.
- **Rich Profiles**: badges, server tags, avatar decorations, nameplates, name styles, effects, frames, boards, and wishlists.
- **Friends & Blocking**: friend requests, nicknames, notes, Active Now, blocking/ignoring, and unblocking from Settings.
- **Multiple accounts**: link and switch between multiple accounts natively.
- **Soft UI sounds** across six selectable sound sets.

### Current gaps

- Activities.
- In-app Discord captchas (opened in your browser when challenged).

## Will Discord ban me?

> [!WARNING]
> Third-party clients are against Discord's Terms of Service. While accounts are
> typically actioned for spam or automation rather than passive client usage, using
> any unofficial client carries inherent risk.

## Where your data goes

- Your credentials remain in your OS keyring and local user data directory; **Yap Energy**
  never phones home or collects telemetry.
- Media and GIFs load directly from their hosts (Discord CDN / Tenor).
- Automatic update checks, when enabled in **Settings → About**, query the GitHub
  Releases API for [`TonkyRaccoon/yapfast`](https://github.com/TonkyRaccoon/yapfast/releases).

## Get started

### Windows 10 and 11

Download from the [latest release](https://github.com/TonkyRaccoon/yapfast/releases/latest):

1. **Installer (`.exe`)**: run `Yap-Energy-…-windows-x64-setup.exe` (installs per user with no UAC prompt; click **More info → Run anyway** if SmartScreen prompts for an unsigned binary).
2. **Portable (`.exe` / `.zip`)**: download `Yap-Energy-…-windows-x64.exe` directly or extract `Yap-Energy-…-windows-x64.zip` and launch `yapfast.exe`.
3. Scan the QR code from Discord mobile (**Settings → Scan QR Code**) to sign in.

Start-with-Windows and tray behavior can be toggled in the installer or **Settings → Advanced**.

### Linux

Download from the [latest release](https://github.com/TonkyRaccoon/yapfast/releases/latest) (X11 and Wayland supported):

- **AppImage**: `Yap-Energy-…-x86_64.AppImage` (`chmod +x` and run; works on distros with glibc >= 2.39 such as Ubuntu 24.04+, Fedora 40+, Debian 13+).
- **Arch package**: `yapfast-…-x86_64.pkg.tar.zst` (`sudo pacman -U <file>`).

<details>
<summary><b>With Nix</b></summary>

<br>

```sh
nix profile add github:TonkyRaccoon/yapfast#yapfast
```

</details>

### Updates

Download new builds from the [releases page](https://github.com/TonkyRaccoon/yapfast/releases).

### Automated builds

[`.github/workflows/release.yml`](.github/workflows/release.yml) builds both Windows (`.exe` installer, standalone `.exe`, portable `.zip`) and Linux (`AppImage`, Arch `.pkg.tar.zst`) artifacts on `workflow_dispatch` or `v*` tag pushes.

## Other questions

<details>
<summary><b>What about Matrix?</b></summary>

<br>

Matrix rooms, Spaces, E2EE, and MatrixRTC voice are supported when built from source
with `--features matrix`; prebuilt releases target Discord-only to keep binaries lean.

</details>

<details>
<summary><b>Why draw on the processor by default?</b></summary>

<br>

Software rendering via `tiny-skia` keeps idle memory near ~30 MB while still running
smoothly on high-refresh monitors. You can switch to GPU (`wgpu`) rendering anytime in
**Settings → Advanced → Render with the GPU**.

</details>

<details>
<summary><b>Can I use Vencord plugins?</b></summary>

<br>

No — **Yap Energy** has no browser engine or JavaScript runtime inside it.

</details>

## Build it yourself

On Windows (Visual Studio C++ Build Tools, Windows SDK, LLVM/Clang, NASM in Developer PowerShell for VS):

```powershell
cargo build --locked --profile fast
cargo run --locked --profile fast -- --preview
cargo test --locked --profile fast --workspace
```

On Linux (using Nix):

```sh
# Local UI preview without an account
nix develop path:./nix --command cargo run --locked --profile fast -- --preview

# Discord client
nix develop path:./nix --command cargo run --locked --profile fast

# With Matrix support
nix develop path:./nix --command cargo run --locked --profile fast --features matrix

# Full checks (format, lint, tests)
scripts/check --fast
```

## License & Credits

**Yap Energy** is free software licensed under the [GNU General Public License v3 or later](LICENSE).

- Originally forked from and built upon **[yapfast](https://github.com/yapfast/yapfast)** — all credit for the native Rust architecture, Discord protocol/voice stack, and UI engine goes to its authors.
- Powered by [iced](https://iced.rs), [Discord Userdoccers](https://docs.discord.food), [LiveKit](https://livekit.io) / WebRTC, [matrix-rust-sdk](https://github.com/matrix-org/matrix-rust-sdk), and [DeepFilterNet](https://github.com/Rikorose/DeepFilterNet).

<sub>Not affiliated with or endorsed by Discord Inc. Discord is a trademark of Discord Inc.</sub>
