#!/usr/bin/env python3
"""Sum proportional RAM over an app's process tree; RSS double-counts shared Qt/WebKit libraries."""
import json
from pathlib import Path
import sys

root = int(sys.argv[1])
parents = {}
for d in Path('/proc').iterdir():
    if d.name.isdigit():
        try:
            parents[int(d.name)] = int((d / 'stat').read_text().rsplit(')', 1)[1].split()[1])
        except (OSError, ValueError, IndexError):
            pass
mine = {root}
while True:
    added = {pid for pid, parent in parents.items() if parent in mine}
    if added <= mine:
        break
    mine |= added
out = []
for pid in sorted(mine):
    try:
        fields = {}
        for line in Path(f'/proc/{pid}/smaps_rollup').read_text().splitlines():
            if ':' in line:
                k, v = line.split(':', 1)
                fields[k] = int(v.split()[0])
        out.append(dict(pid=pid, name=Path(f'/proc/{pid}/comm').read_text().strip(), pss_kb=fields['Pss']))
    except (OSError, ValueError, KeyError):
        pass
print(json.dumps(dict(total_pss_mb=round(sum(p['pss_kb'] for p in out) / 1024, 1), processes=out), indent=2))
