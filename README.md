# Winc PlistEdit Pro plugin

A cross-platform [Winc](https://github.com/DEEIX-AI/winc) plugin for friendly editing of Apple property lists, especially `com.apple.HIToolbox.plist`.

The plugin includes a native Rust plist helper. GitHub Actions builds separate Apple Silicon, Intel macOS, Windows, and Linux bundles for tagged releases, so users do not need Python, Rust, Cargo, or PATH configuration when installing a platform bundle.

## Features

- Recognizes `com.apple.HIToolbox.plist` with XML syntax highlighting.
- Converts XML or binary plists to readable XML in the current editor tab.
- Validates plist files from the command palette.
- Keeps the original file path and lets the normal Winc save write the edited XML back automatically.

## Install

Install the platform bundle from a GitHub Release using Winc **Settings → Plugins → Add Plugin**. Release bundles contain only the helper and manifest for the current platform. For development, use the platform-filtered bundle produced by the workflow or place the native helper in `plugins/plistedit-pro/bin` and remove the other platform variants before running Winc's plugin checker.

A binary plist can be converted with **PlistEdit Pro: Edit as readable XML**. The current tab is replaced with formatted XML, so there is no second tab to close. Saving uses the same original path and writes the XML directly. Make a backup before editing system preferences because macOS `cfprefsd` may rewrite them while applications are running.

The installable plugin is at `plugins/plistedit-pro/plugin.json`. Release bundles are built by `.github/workflows/build.yml`.
