#!/usr/bin/env python3
"""Convert an XML or binary plist in place to readable XML, preserving its data."""
import os, plistlib, sys, tempfile
if len(sys.argv) != 2:
    print("usage: plist_convert.py FILE", file=sys.stderr); raise SystemExit(2)
path = sys.argv[1]
with open(path, "rb") as stream:
    value = plistlib.load(stream)
directory = os.path.dirname(os.path.abspath(path)) or "."
fd, temporary = tempfile.mkstemp(prefix=".plistedit-", suffix=".plist", dir=directory)
os.close(fd)
try:
    with open(temporary, "wb") as stream:
        plistlib.dump(value, stream, fmt=plistlib.FMT_XML, sort_keys=False)
    os.replace(temporary, path)
except Exception:
    try: os.unlink(temporary)
    except OSError: pass
    raise
print(f"Converted {path} to XML")
