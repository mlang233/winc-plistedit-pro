# PlistEdit Pro support for Winc

This plugin adds a visible **Convert plist to editable XML** action for Apple property lists, including binary `com.apple.HIToolbox.plist` files, plus plist validation.

## macOS

The macOS Rust helper is bundled in the plugin. No Python, Rust, Cargo, or PATH setup is needed. Use **Convert plist to XML** from the document toolbar or tab/editor menu.

When the source is a binary plist, the helper leaves the original file untouched and creates an editable XML copy under `.winc-plistedit/`. Winc opens that copy as the active tab automatically. Saving the copy validates it and synchronizes the XML back to the original path through `runOnSave`. The source tab can remain open because it is no longer the document being edited. Winc's declarative plugin API does not provide a way for a plugin to close that source tab automatically.

The copy is deliberate. macOS `cfprefsd` can replace preference files atomically, which makes a hard link unreliable for files such as `com.apple.HIToolbox.plist`. Keeping the editable copy stable lets Winc remain editable while each valid save updates the original path.

## Other platforms

Release bundles include native Linux and Windows Rust helpers built by GitHub Actions. Install the bundle matching the host platform. The helper uses only Rust's standard filesystem APIs and the `plist` crate, with no Python or external runtime dependency.
