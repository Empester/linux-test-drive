"""Re-applies the only two Linux fixes the extracted frontend needs. Idempotent.
Usage: python3 -I patch_frontend.py <frontend/assets/index-*.js>
Both spots test whether a running game's exe path starts with the War Thunder folder using a
hard-coded "\\" separator; on Linux paths use "/"."""
import sys, re
f = sys.argv[1]
s = open(f, encoding='utf8').read()
a = 'n.toLowerCase().replace(/[\\\\/]+$/,"")+"\\\\"'
b = 'startsWith(_e.toLowerCase().replace(/[\\\\/]+$/,"")+"\\\\")'
fixes = [
    (a, 'n.toLowerCase().replace(/[\\\\/]+$/,"")+(n.includes("/")?"/":"\\\\")'),
    (b, 'startsWith(_e.toLowerCase().replace(/[\\\\/]+$/,"")+(_e.includes("/")?"/":"\\\\"))'),
]
# decode list thumbnails off the main thread (the list holds thousands of <img loading=lazy>)
fixes.append(('loading:"lazy",src:g,onError:h}', 'loading:"lazy",decoding:"async",src:g,onError:h}'))
for old, new in fixes:
    if new in s: continue
    assert s.count(old) == 1, f"pattern not found exactly once: {old}"
    s = s.replace(old, new)
open(f, 'w', encoding='utf8').write(s)
print("patched", f)
