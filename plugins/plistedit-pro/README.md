# PlistEdit Pro support for Winc

This plugin adds a visible **Convert plist to XML** action for Apple property lists, including binary `com.apple.HIToolbox.plist` files, plus plist validation.

## macOS

The macOS Apple-silicon Rust helper is bundled in the plugin. No Python, Rust, Cargo, or PATH setup is needed. Use **Convert plist to XML** from the document toolbar or tab/editor menu, then winc reopens the converted file automatically. The command rewrites the same file atomically as XML while preserving its values.

## Other platforms

Linux and Windows currently use the Cargo fallback and require Rust/Cargo. Platform-native bundled helpers can be added in later releases.
