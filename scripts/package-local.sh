#!/usr/bin/env bash
set -euo pipefail
TARGET="${1:?target triple required}"
NAME="${2:?binary name required}"
cargo build --release --manifest-path rust/plist-tool/Cargo.toml --target "$TARGET"
mkdir -p "dist/$NAME/plugins/plistedit-pro/bin"
cp "rust/plist-tool/target/$TARGET/release/"plist-tool* "dist/$NAME/plugins/plistedit-pro/bin/$NAME"
cp plugins/plistedit-pro/plugin.json plugins/plistedit-pro/README.md "dist/$NAME/plugins/plistedit-pro/"
cp README.md LICENSE "dist/$NAME/"
