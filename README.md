# MpvKit

A simple interface for installing, configuring and updating MPV on **Windows x64** and **Arch Linux / CachyOS x86_64 (KDE Wayland)**.

See [what changed in 0.2.1](docs/v0.2.1/notes.md) or [download the latest release](https://github.com/Leovikii/mpvkit/releases/latest).

## Features

- Edit playback settings before installation in a narrow two-page interface.
- See preset updates and reapply configuration manually while keeping your playback choices.
- Install configuration and playback extras together; manage system MPV in Settings.
- Three playback presets, HDR options, naturally sorted folder playlists, subtitle discovery and playback resume.
- Save quality, HDR, autoplay and end behavior directly from the player menu.
- Preview configuration changes and protect manual edits when saving. Confirmed full removal deletes the entire MPV configuration folder; removing system MPV is optional.
- Simplified Chinese and English, with system, light and dark themes.

See [Preset Design](docs/presets.md) for defaults and configuration choices.

## Installation

Download packages from [Releases](https://github.com/Leovikii/mpvkit/releases). Preview builds are marked **Pre-release**.

**Windows:** Download `MpvKit_<version>_x64-setup.exe` from [Releases](https://github.com/Leovikii/mpvkit/releases) and run it to install for the current user. Edit your settings on **Configuration**, then choose **Install all**. Core management uses WinGet and requires Windows App Installer.

**Arch Linux / CachyOS:** Download `mpvkit-bin-0.2.1-1-x86_64.pkg.tar.zst` from Releases and install it with Pacman.

```sh
sudo pacman -U ./mpvkit-bin-0.2.1-1-x86_64.pkg.tar.zst
```

Launch MpvKit from the application menu and choose **Install all** on **Configuration**. If MPV is missing, MpvKit opens a native terminal for Pacman first; package operations require polkit authorization. For future app updates, open **Settings → Check for updates**. MpvKit downloads and verifies the package, shows the installation preview, then requests system authorization for Pacman. Regular `pacman -Syu` does not update this locally installed package.

In **Settings**, choosing **Install** or **Update** for MPV opens the system package manager directly. Follow the prompts in its terminal. **Uninstall** asks for confirmation and keeps your configuration.

When saving, expand **View configuration contents** to inspect the files before confirming. On Windows, **Download and install** downloads and verifies the app update, then starts installation automatically. Preview updates require **Include preview releases**. Linux app updates require a system installation managed by Pacman. Successful app updates request an automatic restart.

Packages use Tauri update signatures. Custom systems requiring signed local packages also need a trusted OpenPGP signature. Each [release](https://github.com/Leovikii/mpvkit/releases) includes checksums for its downloads.

With preset 6, MPV finds external subtitles such as `episode.JPSC.ass` and `episode.en.srt` for `episode.mkv`. Existing users can choose **Reapply configuration** to enable this behavior. Review the preview first. Reapplying replaces manual edits in preset files without a backup.

If the preset is newer than your copy of MpvKit, update the app before saving, repairing or reapplying the configuration. Playback menu changes cannot be saved until then.

After saving your settings, open media with system MPV as usual. MpvKit does not change your default player.

## License

[GPL-3.0-or-later](COPYING.md). Third-party components, fonts and dependencies retain their own licenses and notices.
