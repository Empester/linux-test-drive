import struct, sys, re, os, brotli
exe, out = sys.argv[1], sys.argv[2]
d = open(exe,'rb').read()
pe = struct.unpack_from('<I', d, 0x3c)[0]
nsec = struct.unpack_from('<H', d, pe+6)[0]
optsz = struct.unpack_from('<H', d, pe+20)[0]
base = struct.unpack_from('<Q', d, pe+24+24)[0]
secs=[]
o = pe+24+optsz
for i in range(nsec):
    name,vs,va,rs,rp = struct.unpack_from('<8sIIII', d, o+i*40)
    secs.append((va,vs,rp,rs))
def va2off(va):
    rva = va-base
    for sva,vs,rp,rs in secs:
        if sva <= rva < sva+max(vs,rs): return rp+rva-sva
def off2va(off):
    for sva,vs,rp,rs in secs:
        if rp <= off < rp+rs: return base+sva+off-rp
paths = sorted(set(m.group(0).decode() for m in re.finditer(rb'/(?:index\.html|assets/[A-Za-z0-9_.\-]+\.[a-z0-9]+)', d)))
print(len(paths), 'candidate paths')
n=0
for p in paths:
    pb = p.encode()
    for m in re.finditer(re.escape(pb), d):
        va = off2va(m.start())
        if not va: continue
        needle = struct.pack('<QQ', va, len(pb))
        for r in re.finditer(re.escape(needle), d):
            ptr, ln = struct.unpack_from('<QQ', d, r.start()+16)
            off = va2off(ptr)
            if not off or ln<=0 or ln>20_000_000: continue
            try: data = brotli.decompress(d[off:off+ln])
            except Exception: continue
            dst = os.path.join(out, p.lstrip('/'))
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            open(dst,'wb').write(data); n+=1; print(p, ln, '->', len(data)); break
        else: continue
        break
print(n,'extracted')
