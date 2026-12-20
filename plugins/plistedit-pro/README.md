# PlistEdit Pro support for Winc

This plugin adds a visible **Convert plist to XML** action for Apple property lists, including binary `com.apple.HIToolbox.plist` files, plus plist validation.

## macOS

The macOS Rust helper is bundled in the plugin. No Python, Rust, Cargo, or PATH setup is needed. Use **Convert plist to XML** from the document toolbar or tab/editor menu.

When the source is a binary plist, the helper converts the original file and creates an editable hard-link view under `.winc-plistedit/`. Winc opens that view in a new tab automatically. Both paths refer to the same file, so saving the editable tab updates the original plist and no manual close/reopen step is needed.

## Other platforms

Release bundles include native Linux and Windows Rust helpers built by GitHub Actions. Install the bundle matching the host platform. The helper uses only Rust's standard filesystem APIs and the `plist` crate, with no Python or external runtime dependency.
