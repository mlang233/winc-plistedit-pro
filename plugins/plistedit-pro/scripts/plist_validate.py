#!/usr/bin/env python3
import plistlib, sys
if len(sys.argv) != 2:
    print("usage: plist_validate.py FILE", file=sys.stderr); raise SystemExit(2)
try:
    with open(sys.argv[1], "rb") as stream: value = plistlib.load(stream)
except Exception as exc:
    print(f"Invalid plist: {exc}", file=sys.stderr); raise SystemExit(1)
kind = type(value).__name__
size = len(value) if isinstance(value, (dict, list)) else ""
print(f"Valid property list ({kind}{', ' + str(size) + ' entries' if size != '' else ''})")
