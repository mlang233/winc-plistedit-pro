#!/usr/bin/env python3
"""Read a plist from stdin and emit stable, human-readable XML."""
import plistlib, sys

data = sys.stdin.buffer.read()
try:
    value = plistlib.loads(data)
except Exception as exc:
    print(f"plist-format: cannot parse input: {exc}", file=sys.stderr)
    raise SystemExit(2)
sys.stdout.buffer.write(plistlib.dumps(value, fmt=plistlib.FMT_XML, sort_keys=False))
