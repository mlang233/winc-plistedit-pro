# PlistEdit Pro support for Winc

This plugin adds a visible **Edit plist as XML** action for Apple property lists, including binary `com.apple.HIToolbox.plist` files, plus plist validation.

## macOS

The macOS Rust helper is bundled in the plugin. No Python, Rust, Cargo, or PATH setup is needed. Use **Edit plist as XML** from the document toolbar or tab/editor menu.

When the source is a binary plist, the Rust helper emits readable XML and Winc replaces the current document contents in the same tab. The file path stays unchanged, so the normal Winc save command writes the XML back to the original plist without opening a second tab or requiring a manual close.

Winc validates the property-list structure before the conversion. Make a backup before editing system preferences because macOS `cfprefsd` may rewrite preference files while applications are running.

## Other platforms

Release bundles include native Linux and Windows Rust helpers built by GitHub Actions. Install the bundle matching the host platform. The helper uses only Rust's standard filesystem APIs and the `plist` crate, with no Python or external runtime dependency.
