# MpvKit v0.2.1

- MPV now finds external subtitles with language or edition suffixes such as `episode.JPSC.ass` and `episode.en.srt`. Short video names may also match other subtitles that share the same prefix.
- Configuration previews, player menu saves and status refreshes do less repeated work.
- The configuration and update dialogs share a clearer layout, with improved dark mode, component status labels and accessible controls. Automatic update checks no longer interrupt an open task.
- Settings now opens the package manager directly for MPV installation and updates. Removing MPV still requires confirmation.
- Save previews show the destination and change summary first. Expand **View configuration contents** to review the files.
- Windows app updates download, verify and install with one confirmation. Linux keeps the Pacman transaction preview before installation.
- MpvKit now protects presets created by newer versions from being overwritten during saves, repairs or reapplication.

Existing installations keep their current configuration. Choose **Reapply configuration** to enable the new subtitle preset. Review the changes first. Reapplying replaces manual edits in preset files without a backup and keeps your playback choices and resume data.

Available for Windows x64 and Arch Linux / CachyOS x86_64 (KDE Wayland).
