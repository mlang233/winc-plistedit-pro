# Winc PlistEdit Pro plugin

A cross-platform [Winc](https://github.com/DEEIX-AI/winc) plugin for friendly editing of Apple property lists, especially `com.apple.HIToolbox.plist`.

The plugin includes a native Rust plist helper. The macOS bundle currently includes a universal Apple Silicon/Intel binary. GitHub Actions builds native Windows and Linux bundles for tagged releases, so users do not need Python, Rust, Cargo, or PATH configuration when installing a platform bundle.

## Features

- Recognizes `com.apple.HIToolbox.plist` with XML syntax highlighting.
- Converts XML or binary plists to readable XML and opens an editable view automatically.
- Validates plist files from the command palette.
- Opens a writable XML copy under `.winc-plistedit/` and synchronizes valid saves back to the original plist automatically.

## Install

Install the platform bundle from a GitHub Release using Winc **Settings → Plugins → Add Plugin**. Release bundles contain only the helper and manifest for the current platform. For development, use the platform-filtered bundle produced by the workflow or place the native helper in `plugins/plistedit-pro/bin` and remove the other platform variants before running Winc's plugin checker.

A binary plist can be converted with **PlistEdit Pro: Convert plist to editable XML**. Winc opens a writable XML copy automatically under `.winc-plistedit/` and makes that copy the active tab. Saving the copy validates the XML and synchronizes it back to the original file through the plugin's `runOnSave` command. Winc's declarative plugin API does not expose a command for closing the source tab, so the source tab may remain visible. It does not need to be closed for editing or saving.

The copy is deliberate. macOS `cfprefsd` can replace preference files atomically, which makes a hard link unreliable for files such as `com.apple.HIToolbox.plist`. Keeping the editable copy stable lets Winc remain editable while each save writes the latest valid XML back to the original path.

The installable plugin is at `plugins/plistedit-pro/plugin.json`. Release bundles are built by `.github/workflows/build.yml`.
