<div align="center">

<img src="src-tauri/icons/icon.png" alt="MpvKit" width="84" height="84" />

# MpvKit

A clean, lightweight desktop manager for installing, configuring, and updating **MPV** on **Windows x64** and **Arch Linux / CachyOS x86_64 (KDE Wayland)**.

[![Latest Release](https://img.shields.io/github/v/release/Leovikii/mpvkit?label=release&color=8839EF&style=flat-square)](https://github.com/Leovikii/mpvkit/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64%20%7C%20Arch%20Wayland-4c4f69?style=flat-square)](#installation)
[![License](https://img.shields.io/badge/license-GPL--3.0--or--later-4c4f69?style=flat-square)](COPYING.md)

[Download Latest](https://github.com/Leovikii/mpvkit/releases/latest) &nbsp;|&nbsp; [Preset Design](docs/presets.md)

</div>

MpvKit installs and configures the system MPV player. MPV handles playback and rendering. HDR output depends on your operating system, graphics driver and display.

## Preview

<table>
  <tr>
    <td align="center"><img src="docs/assets/preview-configuration.png" alt="Configuration page (Dark)" width="320" /><br /><sub>Configuration (Dark)</sub></td>
    <td align="center"><img src="docs/assets/preview-settings.png" alt="Settings page (Light)" width="320" /><br /><sub>Settings (Light)</sub></td>
  </tr>
</table>

## Features

- **One-click setup**: Installs system MPV via native package managers alongside curated playback extras (`uosc`, `thumbfast`, and `LXGW WenKai Screen`).
- **Curated playback presets**: Choose between Power saving, Balanced, and High quality, with HDR Auto, natural-order folder playlists, external subtitle discovery, and playback resume.
- **Live player menu**: Switch quality, HDR, autoplay, and end-of-playback behavior directly inside MPV's menu—changes apply immediately and persist automatically.
- **Safe configuration management**: Previews every change before writing, preserves manual edits outside the managed section, and supports clean full removal.
- **Native desktop experience**: Simplified Chinese and English UI with System, Light, and Dark modes, Windows Mica, and KDE Wayland blur support.

For preset details and trade-offs, see [Preset Design](docs/presets.md).

## Installation

Download the package for your system from [GitHub Releases](https://github.com/Leovikii/mpvkit/releases/latest).

### Windows x64

1. Download `MpvKit_<version>_x64-setup.exe` from [Releases](https://github.com/Leovikii/mpvkit/releases/latest) and run it to install for the current user.
2. Requires **Windows App Installer (WinGet)** for managing system MPV.

### Arch Linux / CachyOS x86_64 (KDE Wayland)

1. Download `mpvkit-bin-<version>-1-x86_64.pkg.tar.zst` from [Releases](https://github.com/Leovikii/mpvkit/releases/latest).
2. Install with Pacman:

```sh
sudo pacman -U ./mpvkit-bin-<version>-1-x86_64.pkg.tar.zst
```

> Direct upgrades and configuration migration are supported from **v0.2.0 stable** onward. Earlier alpha, beta, and RC builds are not supported.

## Usage

### 1. First-time Setup (**Configuration**)

- Pick a **Quality** preset (**Balanced** is recommended for everyday use).
- Click **Install all**. If MPV is missing, MpvKit opens your system package manager (`WinGet` or `Pacman`) first, then installs the configuration and playback extras.
- Once MPV is installed, the bottom left of **Configuration** shows whether MPV opens all, some or none of the supported video formats (MP4, MKV, WebM, AVI, MOV and MPEG). Choose **Set as default player** or **Default for some formats** to change them.
- Windows opens system settings for you to choose the defaults. On KDE, review the existing associations and confirm once to change those video formats. You can also open system settings. Return to MpvKit to refresh the status.

### 2. Daily Playback (Inside **MPV**)

- Right-click the video or click the **More** (`⋯`) button in the player bar to switch **Quality**, **HDR**, **Speed**, **Autoplay**, and **When finished**.
- Changes to Quality, HDR, Autoplay, and When finished take effect immediately and are saved as your new defaults.

### 3. Managing MPV & Updates (**Settings**)

- **Display language & Appearance mode**: Follow your system or switch manually between Simplified Chinese / English and Light / Dark modes.
- **MPV**: Click **Install** or **Update** to launch your native package manager directly, or **Uninstall** to remove MPV while keeping your configuration.
- **Application updates**: MpvKit checks for updates automatically and lets you update in-app (toggle **Include preview releases** to receive pre-release builds). On Windows, **Download and install** handles everything in one confirmation; on Arch Linux, review the Pacman preview and authorize when prompted.
- **Updating presets & uninstalling**: When a new version includes preset changes, click **Reapply configuration** on the **Configuration** page to review and apply them. **Uninstall all** removes the MPV configuration folder after confirmation (removing system MPV is optional).

## License

[GPL-3.0-or-later](COPYING.md). Third-party components, fonts, and dependencies retain their own licenses and notices.
