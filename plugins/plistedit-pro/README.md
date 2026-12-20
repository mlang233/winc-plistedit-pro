# PlistEdit Pro support for Winc

This plugin makes `com.apple.HIToolbox.plist` open with XML highlighting and two-space indentation. It adds commands to convert an Apple property list, including a binary plist, to editable XML and to validate it.

Install with Winc Settings → Plugins → Add Plugin and select this folder or a ZIP of it. Rust and Cargo must be available as `cargo` on the host.

The conversion command writes the XML atomically to the same path. Make a backup first when working with system preferences. Formatting reads the current document from standard input and emits XML, so it can also be used through Winc's Format Document command.
