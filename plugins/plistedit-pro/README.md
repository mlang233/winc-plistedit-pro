# PlistEdit Pro support for Winc

This plugin adds a visible **Convert plist to XML** toolbar/menu action for Apple property lists, including binary `com.apple.HIToolbox.plist` files. It also adds validation and XML formatting.

## Important for binary plists

Winc must read a file before a plugin can edit it. A binary plist therefore shows Winc's binary-file placeholder when first opened. Use **Convert plist to XML** from the document toolbar or tab/editor menu, then close and reopen the file. The command rewrites the same file atomically as XML while preserving its values.

## Requirements

Rust and Cargo must be available as `cargo` on the host. The first command run downloads the `plist` crate and builds the helper. Later runs reuse the build.
