//! Reading ground heights out of Dagor `DBLD3x64` level files (`levels/*.bin`).
//!
//! Format taken from the open-source Dagor Engine (`loadLevel.cpp`, `heightmapPhysHandler.cpp`,
//! `compressedHeightmap.cpp`): after a 12-byte header the file is a list of blocks
//! `[u32 len | flags<<30][u32 tag][payload]`. The `HM2` block holds a block-compressed 16-bit
//! heightmap whose chunks are Oodle (flag 2), zstd (flag 1) or LZMA (flag 0).
use crate::{err, Res};
use std::path::Path;

const OODLE: u32 = 2;
const ZSTD: u32 = 1;

pub struct Block {
    pub tag: [u8; 4],
    pub start: usize,
    pub len: usize,
}

pub struct Level {
    pub data: Vec<u8>,
    pub blocks: Vec<Block>,
}

fn u32le(d: &[u8], o: usize) -> Res<u32> {
    d.get(o..o + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).ok_or_else(|| "Heightmap Data Short".to_string())
}
fn f32le(d: &[u8], o: usize) -> Res<f32> {
    u32le(d, o).map(f32::from_bits)
}

impl Level {
    pub fn open(path: &Path) -> Res<Level> {
        let data = std::fs::read(path).map_err(|e| format!("Can't read {}: {e}", path.display()))?;
        Level::parse(data)
    }

    pub fn parse(data: Vec<u8>) -> Res<Level> {
        if data.len() < 12 || &data[..8] != b"DBLD3x64" {
            return Err("Not a Level File".into());
        }
        let mut blocks = vec![];
        let mut o = 12usize;
        while o + 8 <= data.len() {
            let len = (u32le(&data, o)? & 0x3FFF_FFFF) as usize;
            let tag: [u8; 4] = data[o + 4..o + 8].try_into().unwrap();
            if len < 4 || o + 4 + len > data.len() {
                break;
            }
            blocks.push(Block { tag, start: o + 8, len: len - 4 });
            o += 4 + len;
            if tag == *b"\0END" {
                break;
            }
        }
        Ok(Level { data, blocks })
    }

    pub fn find(&self, tag: &[u8; 4]) -> impl Iterator<Item = &Block> {
        let t = *tag;
        self.blocks.iter().filter(move |b| b.tag == t)
    }

    pub fn payload(&self, b: &Block) -> &[u8] {
        &self.data[b.start..b.start + b.len]
    }
}

/// Inflate one compressed chunk of known decoded size.
fn inflate(flags: u32, src: &[u8], out_len: usize) -> Res<Vec<u8>> {
    match flags {
        OODLE => {
            let mut out = vec![0u8; out_len];
            let n = oozextract::Extractor::new().read_from_slice(src, &mut out).map_err(|e| format!("oodle: {e:?}"))?;
            if n < out_len {
                return Err(format!("oodle: short output ({n} < {out_len})"));
            }
            Ok(out)
        }
        ZSTD => zstd::bulk::decompress(src, out_len).map_err(|e| format!("zstd: {e}")),
        _ => Err("lzma: unsupported compression".into()),
    }
}

/// A decoded heightmap, 16-bit samples with the affine transform to world units.
pub struct Hm2 {
    pub cell: f32,
    pub hmin: f32,
    pub hdelta: f32,
    pub ox: f32,
    pub oz: f32,
    pub w: usize,
    pub h: usize,
    pub main: bool,
    pub excl: [i32; 4],
    pub raw: Vec<u16>,
}

impl Hm2 {
    pub fn height_at_px(&self, x: usize, y: usize) -> f32 {
        self.hmin + self.raw[y * self.w + x] as f32 * (self.hdelta / 65535.0)
    }

    /// World-space rectangle covered: (x0, z0, x1, z1).
    pub fn world_rect(&self) -> (f32, f32, f32, f32) {
        (self.ox, self.oz, self.ox + (self.w - 1) as f32 * self.cell, self.oz + (self.h - 1) as f32 * self.cell)
    }

    /// Bilinear height at a world position, `None` outside the map.
    pub fn sample(&self, x: f32, z: f32) -> Option<f32> {
        let fx = (x - self.ox) / self.cell;
        let fz = (z - self.oz) / self.cell;
        if fx < 0.0 || fz < 0.0 || fx > (self.w - 1) as f32 || fz > (self.h - 1) as f32 {
            return None;
        }
        let (x0, z0) = ((fx.floor() as usize).min(self.w - 2), (fz.floor() as usize).min(self.h - 2));
        let (tx, tz) = (fx - x0 as f32, fz - z0 as f32);
        let g = |x, y| self.height_at_px(x, y);
        let top = g(x0, z0) * (1.0 - tx) + g(x0 + 1, z0) * tx;
        let bot = g(x0, z0 + 1) * (1.0 - tx) + g(x0 + 1, z0 + 1) * tx;
        Some(top * (1.0 - tz) + bot * tz)
    }
}

pub fn decode_hm2(p: &[u8]) -> Res<Hm2> {
    let cell = f32le(p, 0)?;
    let hmin = f32le(p, 4)?;
    let hdelta = f32le(p, 8)?;
    let ox = f32le(p, 12)?;
    let oz = f32le(p, 16)?;
    let wv = u32le(p, 20)?;
    let hv = u32le(p, 24)?;
    let (ver, w) = ((wv >> 24) as i32, (wv & 0xFF_FFFF) as usize);
    let (main, h) = (hv >> 31 != 0, (hv & 0x7FFF_FFFF) as usize);
    let excl = [u32le(p, 28)? as i32, u32le(p, 32)? as i32, u32le(p, 36)? as i32, u32le(p, 40)? as i32];
    if w == 0 || h == 0 || w * h > 1 << 28 {
        return Err("Heightmap Data Short".into());
    }
    let mut pos = 44;

    let raw = match ver {
        2 => {
            let extra = u32le(p, pos)?;
            pos += 4;
            let shift = (extra & 0xFF) as usize;
            let hrb_sub = if extra & 0xF00 != 0 { 1usize << ((extra >> 8) & 0xF) } else { 0 };
            let chunk_sz = (extra & !0xFFF) as usize;
            if shift > 5 || w % (1 << shift) != 0 || h % (1 << shift) != 0 {
                return Err("Heightmap Data Short".into());
            }
            let (bw, bh) = (w >> shift, h >> shift);
            let nblocks = bw * bh;
            let bsize_shift = shift * 2;
            let hdr = nblocks * 4;
            let hrb_bytes = if hrb_sub > 0 {
                let lev = (w / hrb_sub).trailing_zeros();
                ((4usize.pow(lev) - 1) / 3) * 16
            } else {
                0
            };
            let blocks_per_chunk = chunk_sz >> bsize_shift;
            let chunk_cnt = if chunk_sz > 0 { (nblocks + blocks_per_chunk - 1) / blocks_per_chunk } else { 0 };

            let next_chunk = |pos: &mut usize| -> Res<(u32, &[u8])> {
                let l = u32le(p, *pos)?;
                let (fl, len) = (l >> 30, (l & 0x3FFF_FFFF) as usize);
                let s = p.get(*pos + 4..*pos + 4 + len).ok_or_else(|| "Heightmap Data Short".to_string())?;
                *pos += 4 + len;
                Ok((fl, s))
            };

            let mut info = vec![0u8; hdr];
            let mut var = vec![0u8; nblocks << bsize_shift];
            if chunk_cnt == 0 {
                let (fl, s) = next_chunk(&mut pos)?;
                let out = inflate(fl, s, hdr + var.len() + hrb_bytes)?;
                info.copy_from_slice(&out[..hdr]);
                let vl = var.len();
                var.copy_from_slice(&out[hdr..hdr + vl]);
            } else {
                let (fl, s) = next_chunk(&mut pos)?;
                let out = inflate(fl, s, hdr + hrb_bytes)?;
                info.copy_from_slice(&out[..hdr]);
                for c in 1..=chunk_cnt {
                    let b0 = (c - 1) * blocks_per_chunk;
                    let b1 = nblocks.min(c * blocks_per_chunk);
                    let (fl, s) = next_chunk(&mut pos)?;
                    let out = inflate(fl, s, (b1 - b0) << bsize_shift)?;
                    var[b0 << bsize_shift..b1 << bsize_shift].copy_from_slice(&out);
                }
            }
            // per-block delta coding
            for blk in var.chunks_mut(1 << bsize_shift) {
                let mut last = blk[0];
                for v in &mut blk[1..] {
                    last = last.wrapping_add(*v);
                    *v = last;
                }
            }
            let mut raw = vec![0u16; w * h];
            let bwid = 1usize << shift;
            for by in 0..bh {
                for bx in 0..bw {
                    let bid = bx + by * bw;
                    let mn = u16::from_le_bytes([info[bid * 4], info[bid * 4 + 1]]) as u32;
                    let delta = u16::from_le_bytes([info[bid * 4 + 2], info[bid * 4 + 3]]) as u32;
                    let base = bid << bsize_shift;
                    for j in 0..bwid {
                        for i in 0..bwid {
                            let v = var[base + i + (j << shift)] as u32;
                            raw[(by * bwid + j) * w + bx * bwid + i] = (mn + (v * delta + 127) / 255) as u16;
                        }
                    }
                }
            }
            raw
        }
        0 | 1 => {
            let l = u32le(p, pos)?;
            let (fl, len) = (l >> 30, (l & 0x3FFF_FFFF) as usize);
            let s = p.get(pos + 4..pos + 4 + len).ok_or_else(|| "Heightmap Data Short".to_string())?;
            let out = inflate(fl, s, w * h * 2)?;
            let mut raw: Vec<u16> = out.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            if ver == 1 {
                for row in raw.chunks_mut(w) {
                    for x in 1..w {
                        row[x] = row[x].wrapping_add(row[x - 1]);
                    }
                }
            }
            raw
        }
        v => return Err(format!("Unknown heightmap version {v}")),
    };
    Ok(Hm2 { cell, hmin, hdelta, ox, oz, w, h, main, excl, raw })
}

pub fn heightmaps(lv: &Level) -> Res<Vec<Hm2>> {
    lv.find(b"\0HM2").map(|b| decode_hm2(lv.payload(b)).map_err(err)).collect()
}

// ---------------------------------------------------------------------------------------------
// Land tracer: the landmesh's collision triangles, stored inside the `lmap` block.
// ---------------------------------------------------------------------------------------------

/// Decoded, cell-local triangle soup of the land mesh.
pub struct Tracer {
    pub cx: usize,
    pub cy: usize,
    pub cell: f32,
    pub origin: [f32; 3],
    pub bbox: [[f32; 3]; 2],
    /// per cell: world-space vertices and triangle indices into them
    pub cells: Vec<(Vec<[f32; 3]>, Vec<u32>)>,
}

/// Raw, decompressed tracer dump of a level (after the leading size int), plus its format tag.
pub fn tracer_dump(lv: &Level) -> Res<Option<Vec<u8>>> {
    let Some(b) = lv.find(b"lmap").next() else { return Ok(None) };
    let p = lv.payload(b);
    if p.len() < 52 || &p[..4] != b"lndm" || u32le(p, 4)? != 4 {
        return Err("Not a Level File".into());
    }
    let rt = u32le(p, 48)? as usize;
    if rt == 0 {
        return Ok(None);
    }
    let hdr = 36 + rt - 4;
    let l = u32le(p, hdr)?;
    let (fl, clen) = (l >> 30, (l & 0x3FFF_FFFF) as usize);
    let body = p.get(hdr + 4..hdr + 4 + clen).ok_or_else(|| "Heightmap Data Short".to_string())?;
    let out = match fl {
        OODLE => {
            let src_sz = u32le(body, 0)? as usize;
            if src_sz > 1 << 30 {
                return Err("Heightmap Data Short".into());
            }
            inflate(OODLE, &body[4..], src_sz)?
        }
        ZSTD => zstd::stream::decode_all(body).map_err(|e| format!("zstd: {e}"))?,
        _ => return Err("lzma: unsupported compression".into()),
    };
    Ok(Some(out))
}

fn read_f32s<const N: usize>(d: &[u8], o: usize) -> Res<[f32; N]> {
    let mut a = [0f32; N];
    for (i, v) in a.iter_mut().enumerate() {
        *v = f32le(d, o + i * 4)?;
    }
    Ok(a)
}

impl Tracer {
    /// Parse the decompressed dump (`[i32 dump_size]["LTdump" ...]`, see `landRayTracerSoA4.cpp`).
    pub fn from_dump(d: &[u8]) -> Res<Tracer> {
        if d.len() < 4 + 78 || &d[4..10] != b"LTdump" {
            return Err("Not a Level File".into());
        }
        let mut o = 10;
        let cx = u32le(d, o)? as usize;
        let cy = u32le(d, o + 4)? as usize;
        let cell = f32le(d, o + 8)?;
        let origin = read_f32s::<3>(d, o + 12)?;
        let bb = read_f32s::<6>(d, o + 24)?;
        o += 48;
        if cx > 4096 || cy > 4096 || !(cell > 0.0) || !cell.is_finite() {
            return Err("Not a Level File".into());
        }
        let section = |o: &mut usize, elem: usize| -> Res<(usize, usize)> {
            let n = u32le(d, *o)? as usize;
            *o += 4;
            let start = *o;
            *o = start.checked_add(n.checked_mul(elem).ok_or("index data past end")?).ok_or("index data past end")?;
            if *o > d.len() {
                return Err("index data past end".to_string());
            }
            Ok((n, start))
        };
        let (ncell, cells_at) = section(&mut o, 64)?;
        if ncell != cx * cy {
            return Err("Not a Level File".into());
        }
        section(&mut o, 4)?;
        section(&mut o, 4)?;
        let (nf, faces_at) = section(&mut o, 2)?;
        let (nv, verts_at) = section(&mut o, 8).map_err(|_| "vertex data past end".to_string())?;
        let rec = |i: usize| cells_at + i * 64;
        let mut out = Vec::with_capacity(ncell);
        for i in 0..ncell {
            let r = rec(i);
            let ofs = read_f32s::<4>(d, r)?;
            let scale = read_f32s::<4>(d, r + 16)?;
            // record: ofs[4] scale[4] maxHt gridHtStart gridStart fistartGridsize facesStart vertsStart resv[2]
            let rd = |r: usize, k: usize| -> Res<usize> { Ok(u32le(d, r + 36 + k * 4)? as usize) };
            let (fs, vs) = (rd(r, 3)?, rd(r, 4)?);
            let (fe, ve) = if i + 1 < ncell { (rd(rec(i + 1), 3)?, rd(rec(i + 1), 4)?) } else { (nf, nv) };
            if vs > ve || ve > nv || fs > fe || fe > nf {
                return Err("vertex data past end".into());
            }
            let (cnv, cnf) = (ve - vs, fe - fs);
            if cnf < 3 || cnv == 0 || cnf % 3 != 0 {
                out.push((vec![], vec![]));
                continue;
            }
            let mut verts = Vec::with_capacity(cnv);
            for v in 0..cnv {
                let q = verts_at + (vs + v) * 8;
                let u = |k: usize| u16::from_le_bytes([d[q + k * 2], d[q + k * 2 + 1]]) as f32;
                verts.push([u(0) * scale[0] + ofs[0], u(1) * scale[1] + ofs[1], u(2) * scale[2] + ofs[2]]);
            }
            let mut idx = Vec::with_capacity(cnf);
            for f in 0..cnf {
                let q = faces_at + (fs + f) * 2;
                let vi = u16::from_le_bytes([d[q], d[q + 1]]) as u32;
                if vi as usize >= cnv {
                    return Err("bad index sequence".into());
                }
                idx.push(vi);
            }
            out.push((verts, idx));
        }
        Ok(Tracer { cx, cy, cell, origin, bbox: [[bb[0], bb[1], bb[2]], [bb[3], bb[4], bb[5]]], cells: out })
    }

    /// Highest triangle surface above (x, z), if any triangle covers it.
    pub fn height(&self, x: f32, z: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for (v, idx) in &self.cells {
            for t in idx.chunks_exact(3) {
                if let Some(y) = tri_height(&v[t[0] as usize], &v[t[1] as usize], &v[t[2] as usize], x, z) {
                    best = Some(best.map_or(y, |b| b.max(y)));
                }
            }
        }
        best
    }
}

/// Height of triangle `abc` at (x, z) when the point lies inside it (xz projection).
pub fn tri_height(a: &[f32; 3], b: &[f32; 3], c: &[f32; 3], x: f32, z: f32) -> Option<f32> {
    let d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
    if d.abs() < 1e-12 {
        return None;
    }
    let l1 = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d;
    let l2 = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d;
    let l3 = 1.0 - l1 - l2;
    const E: f32 = -1e-4;
    (l1 >= E && l2 >= E && l3 >= E).then(|| l1 * a[1] + l2 * b[1] + l3 * c[1])
}

// ---------------------------------------------------------------------------------------------
// Ground: everything the engine takes the max of when asked "how high is the land here?"
// ---------------------------------------------------------------------------------------------

pub struct Ground {
    pub hms: Vec<Hm2>,
    pub tracer: Option<Tracer>,
}

/// Where a `levels/<x>.bin` path lives: the mod/custom folder wins over the stock folder.
pub fn find_level(wt: &str, level: &str) -> Res<std::path::PathBuf> {
    let name = level.replace('\\', "/");
    let name = name.trim_start_matches('/');
    let name = name.strip_prefix("levels/").or_else(|| name.strip_prefix("Levels/")).unwrap_or(name);
    if name.is_empty() || name.contains('/') || name.contains("..") || !name.to_ascii_lowercase().ends_with(".bin") {
        return Err(format!("Bad level {level}"));
    }
    let root = Path::new(wt);
    for dir in ["content/pkg_local/levels", "levels"] {
        let p = crate::fsx::resolve_ci(root, &format!("{dir}/{name}"))?;
        if p.is_file() {
            return Ok(p);
        }
    }
    Err(format!("Can't read levels/{name}"))
}

impl Ground {
    pub fn load(path: &Path) -> Res<Ground> {
        let lv = Level::open(path)?;
        let hms = heightmaps(&lv)?;
        let tracer = match tracer_dump(&lv)? {
            Some(d) => Some(Tracer::from_dump(&d)?),
            None => None,
        };
        if hms.is_empty() && tracer.is_none() {
            return Err("No Ground in This Level".into());
        }
        Ok(Ground { hms, tracer })
    }

    /// World rectangle (x0, z0, x1, z1) covered by any ground source.
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        let mut r = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut add = |a: f32, b: f32, c: f32, d: f32| {
            r = (r.0.min(a), r.1.min(b), r.2.max(c), r.3.max(d));
        };
        for h in &self.hms {
            let (a, b, c, d) = h.world_rect();
            add(a, b, c, d);
        }
        if let Some(t) = &self.tracer {
            add(t.bbox[0][0], t.bbox[0][2], t.bbox[1][0], t.bbox[1][2]);
        }
        r
    }

    pub fn height(&self, x: f32, z: f32) -> Option<f32> {
        let mut best = self.tracer.as_ref().and_then(|t| t.height(x, z));
        for h in &self.hms {
            if let Some(v) = h.sample(x, z) {
                best = Some(best.map_or(v, |b| b.max(v)));
            }
        }
        best
    }

    /// `[x0, z0, step, w, h, heights…]` as little-endian f32, rows running in +z. Sample (i, j) is
    /// the ground at `(x0 + i*step, z0 + j*step)`; uncovered samples take the lowest known height.
    pub fn grid(&self, max_side: usize) -> Vec<f32> {
        let (bx0, bz0, bx1, bz1) = self.bounds();
        let span = (bx1 - bx0).max(bz1 - bz0).max(1.0);
        let mut step = 1.0f32;
        while span / step > max_side as f32 {
            step *= 2.0;
        }
        let x0 = (bx0 / step).floor() * step;
        let z0 = (bz0 / step).floor() * step;
        let w = (((bx1 - x0) / step).ceil() as usize + 1).max(2);
        let h = (((bz1 - z0) / step).ceil() as usize + 1).max(2);
        let mut g = vec![f32::NAN; w * h];

        if let Some(t) = &self.tracer {
            for (v, idx) in &t.cells {
                for tri in idx.chunks_exact(3) {
                    let (a, b, c) = (&v[tri[0] as usize], &v[tri[1] as usize], &v[tri[2] as usize]);
                    let lo = |k: usize, o: f32| ((a[k].min(b[k]).min(c[k]) - o) / step).ceil().max(0.0) as usize;
                    let hi = |k: usize, o: f32, n: usize| (((a[k].max(b[k]).max(c[k]) - o) / step).floor() as isize).min(n as isize - 1);
                    let (i0, i1, j0, j1) = (lo(0, x0), hi(0, x0, w), lo(2, z0), hi(2, z0, h));
                    if i1 < 0 || j1 < 0 {
                        continue;
                    }
                    for j in j0..=j1 as usize {
                        for i in i0..=i1 as usize {
                            if let Some(y) = tri_height(a, b, c, x0 + i as f32 * step, z0 + j as f32 * step) {
                                let s = &mut g[j * w + i];
                                if s.is_nan() || y > *s {
                                    *s = y;
                                }
                            }
                        }
                    }
                }
            }
        }
        for j in 0..h {
            for i in 0..w {
                let (x, z) = (x0 + i as f32 * step, z0 + j as f32 * step);
                for hm in &self.hms {
                    if let Some(v) = hm.sample(x, z) {
                        let s = &mut g[j * w + i];
                        if s.is_nan() || v > *s { *s = v; }
                    }
                }
            }
        }
        let floor = g.iter().copied().filter(|v| !v.is_nan()).fold(f32::MAX, f32::min);
        let floor = if floor == f32::MAX { 0.0 } else { floor };
        for v in &mut g {
            if v.is_nan() { *v = floor; }
        }
        let mut out = vec![x0, z0, step, w as f32, h as f32];
        out.extend(g);
        out
    }
}

impl Ground {
    /// Height used where no source covers a point: the lowest ground the level has.
    pub fn floor(&self) -> f32 {
        let hm = self.hms.iter().map(|h| h.hmin);
        let tr = self.tracer.iter().map(|t| t.bbox[0][1]);
        hm.chain(tr).fold(f32::MAX, f32::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The custom map ships with the app (resources/maps), so these run without a game install.
    fn sample() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/maps/Empester_Testdrive.bin")
    }

    #[test]
    fn walks_blocks_and_decodes_the_detail_heightmap() {
        let lv = Level::open(&sample()).unwrap();
        for t in [b"lmap", b"LMp2", b"hspl"] {
            assert_eq!(lv.find(t).count(), 1, "{}", String::from_utf8_lossy(t));
        }
        let hms = heightmaps(&lv).unwrap();
        assert_eq!(hms.len(), 1);
        let h = &hms[0];
        assert_eq!((h.w, h.h, h.cell, h.main), (2048, 2048, 1.0, false));
        assert_eq!(h.world_rect(), (-1024.0, -1024.0, 1023.0, 1023.0));
        let (mn, mx) = h.raw.iter().fold((u16::MAX, 0), |(a, b), &v| (a.min(v), b.max(v)));
        assert!((h.hmin + mn as f32 * h.hdelta / 65535.0 - -11.2).abs() < 0.1);
        assert!((h.hmin + mx as f32 * h.hdelta / 65535.0 - 107.7).abs() < 0.1);
    }

    #[test]
    fn tracer_covers_the_island_and_meets_the_heightmap() {
        let g = Ground::load(&sample()).unwrap();
        let t = g.tracer.as_ref().unwrap();
        assert_eq!((t.cx, t.cy, t.cell), (16, 16, 512.0));
        assert_eq!(t.cells.iter().map(|c| c.1.len() / 3).sum::<usize>(), 266_148);
        // along the detail map's border the two sources agree (rows run +z)
        let hm = &g.hms[0];
        let (mut sum, mut n) = (0.0f32, 0);
        for k in 0..100 {
            let a = -1000.0 + k as f32 * 20.0;
            for (x, z) in [(a, -1024.5f32), (a, 1024.5), (-1024.5, a), (1024.5, a)] {
                if let (Some(th), Some(h1)) = (t.height(x, z), hm.sample(x.clamp(-1023.0, 1023.0), z.clamp(-1023.0, 1023.0))) {
                    sum += (th - h1).abs();
                    n += 1;
                }
            }
        }
        assert!(n > 100 && sum / (n as f32) < 0.5, "mean seam error {}", sum / n as f32);
    }

    #[test]
    fn grid_has_the_shape_the_map_view_expects() {
        let g = Ground::load(&sample()).unwrap();
        let v = g.grid(1024);
        let (x0, z0, step, w, h) = (v[0], v[1], v[2], v[3] as usize, v[4] as usize);
        assert_eq!((x0, z0, step), (-4096.0, -4096.0, 8.0));
        assert_eq!(v.len(), 5 + w * h);
        assert!(v[5..].iter().all(|x| x.is_finite() && *x > -70.0 && *x < 300.0));
        // centre of the island sits on the detail heightmap: grid agrees with a direct sample
        let (i, j) = (((0.0 - x0) / step) as usize, ((0.0 - z0) / step) as usize);
        let direct = g.height(0.0, 0.0).unwrap();
        assert!((v[5 + j * w + i] - direct).abs() < 2.0);
        assert!(g.height(100000.0, 0.0).is_none());
    }

    #[test]
    fn rejects_non_levels_and_bad_paths() {
        assert_eq!(Level::parse(b"not a level at all".to_vec()).err().unwrap(), "Not a Level File");
        let d = tempfile::tempdir().unwrap();
        let w = d.path().to_str().unwrap();
        for bad in ["levels/../x.bin", "levels/a/b.bin", "levels/x.txt", ""] {
            assert!(find_level(w, bad).is_err(), "{bad}");
        }
        std::fs::create_dir_all(d.path().join("Content/pkg_local/Levels")).unwrap();
        std::fs::write(d.path().join("Content/pkg_local/Levels/Foo.bin"), b"x").unwrap();
        assert!(find_level(w, "levels/foo.bin").unwrap().ends_with("Content/pkg_local/Levels/Foo.bin"));
    }
}
