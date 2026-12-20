# Winc PlistEdit Pro plugin

A cross-platform [Winc](https://github.com/DEEIX-AI/winc) plugin for friendly editing of Apple property lists, especially `com.apple.HIToolbox.plist`.

The plugin includes a native Rust plist helper. The macOS bundle currently includes a universal Apple Silicon/Intel binary. GitHub Actions builds native Windows and Linux bundles for tagged releases, so users do not need Python, Rust, Cargo, or PATH configuration when installing a platform bundle.

## Features

- Recognizes `com.apple.HIToolbox.plist` with XML syntax highlighting.
- Converts XML or binary plists to readable XML and opens an editable view automatically.
- Validates plist files from the command palette.
- The editable view is a hard link to the original path, so saving it updates the original plist without a manual close/reopen step.

## Install

Install the platform bundle from a GitHub Release using Winc **Settings → Plugins → Add Plugin**. For development, choose `plugins/plistedit-pro` directly. A binary plist can be converted with **PlistEdit Pro: Convert plist to readable XML**. Winc opens the editable hard-link view automatically under `.winc-plistedit/`, and saving that tab updates the original file.

The installable plugin is at `plugins/plistedit-pro/plugin.json`. Release bundles are built by `.github/workflows/build.yml`.
