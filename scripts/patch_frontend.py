"""Re-applies the only two Linux fixes the extracted frontend needs. Idempotent.
Usage: python3 -I patch_frontend.py <frontend/assets/index-*.js>
Both spots test whether a running game's exe path starts with the War Thunder folder using a
hard-coded "\\" separator; on Linux paths use "/"."""
import sys, re
f = sys.argv[1]
s = open(f, encoding='utf8').read()

# `<x>.toLowerCase().replace(/[\\/]+$/,"")+"\\"` -> the separator follows the path itself.
# Matched by pattern, not by literal text: the minifier renames these locals every release
# (alpha.24.3 called it `n`, alpha.25 renames them again).
pat = re.compile(r'([A-Za-z_$][\w$]{0,4})\.toLowerCase\(\)\.replace\(/\[\\\\/\]\+\$/,""\)\+\s*"\\\\"')
linux = lambda m: '%s.toLowerCase().replace(/[\\\\/]+$/,"")+(%s.includes("/")?"/":"\\\\")' % (m.group(1), m.group(1))
if 'includes("/")?"/"' not in s:
    hits = pat.findall(s)
    assert hits, "no Windows path separator check found in the bundle"
    s = pat.sub(linux, s)

# decode list thumbnails off the main thread (the list holds thousands of <img loading=lazy>)
lazy_pat = re.compile(r'loading:"lazy",src:([A-Za-z_$][\w$]{0,6}),onError:([A-Za-z_$][\w$]{0,6})\}')
if 'decoding:"async"' not in s:
    assert lazy_pat.search(s), "lazy image anchor not found"
    s = lazy_pat.sub(lambda m: 'loading:"lazy",decoding:"async",src:%s,onError:%s}' % (m.group(1), m.group(2)), s, count=1)

open(f, 'w', encoding='utf8').write(s)
print("patched", f)
