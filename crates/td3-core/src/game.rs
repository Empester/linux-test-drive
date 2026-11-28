//! Reading War Thunder's own data out of `aces.vromfs.bin` (via `wt_blk`, the same crate the
//! original links) and plain files out of the install folder.
use crate::fsx::{read_ci, resolve_ci};
use crate::terrain::{find_level, Ground};
use crate::{err, Res};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use wt_blk::vromf::{BlkOutputFormat, File, FileFilter, VromfUnpacker};

type Cached = (PathBuf, SystemTime, Arc<VromfUnpacker>);
static CACHE: Mutex<Option<Cached>> = Mutex::new(None);
static LAST_USE: Mutex<Option<Instant>> = Mutex::new(None);
static SWEEPER: std::sync::Once = std::sync::Once::new();
const IDLE_DROP: Duration = Duration::from_secs(45);

/// The decoded vromf (~60 MB) and a level's heightmap (up to ~60 MB) are only worth keeping while the
/// user is working: drop both after a quiet spell so an idle app stays small.
fn touch() {
    *LAST_USE.lock().unwrap() = Some(Instant::now());
    SWEEPER.call_once(|| {
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(10));
            let idle = LAST_USE.lock().unwrap().is_none_or(|t| t.elapsed() > IDLE_DROP);
            if idle {
                let held = CACHE.lock().unwrap().take().is_some() | GROUND.lock().unwrap().take().is_some();
                // dropping alone leaves the pages with the allocator: hand them back to the system
                if held {
                    crate::mem::trim();
                }
            }
        });
    });
}

fn vromf(wt: &str) -> Res<Arc<VromfUnpacker>> {
    touch();
    let path = resolve_ci(Path::new(wt), "aces.vromfs.bin")?;
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).map_err(|e| format!("Can't read aces.vromfs.bin: {e}"))?;
    let mut g = CACHE.lock().unwrap();
    if let Some((p, m, u)) = g.as_ref() {
        if *p == path && *m == mtime {
            return Ok(u.clone());
        }
    }
    let file = File::new(&path).map_err(|e| format!("Can't read aces.vromfs.bin: {e}"))?;
    let u = Arc::new(VromfUnpacker::from_file(&file, false).map_err(|e| format!("Can't open aces.vromfs.bin: {e}"))?);
    *g = Some((path, mtime, u.clone()));
    Ok(u)
}

/// Only the data the test-drive builder needs.
const READABLE: [&str; 4] =
    ["gamedata/flightmodels/", "gamedata/weapons/", "gamedata/units/tankmodels/", "gamedata/sensors/"];

pub fn read_game_file(wt: &str, path: &str) -> Res<String> {
    let p = path.replace('\\', "/").trim_start_matches('/').to_ascii_lowercase();
    if !READABLE.iter().any(|r| p.starts_with(r)) || p.contains("..") {
        return Err(format!("Refusing to touch {path}"));
    }
    let p = if p.ends_with(".blk") { p } else { format!("{p}.blk") };
    let u = vromf(wt)?;
    let f = u
        .unpack_one(Path::new(&p), Some(BlkOutputFormat::BlkText), false, FileFilter::All)
        .map_err(|_| format!("{p} isn't in this War Thunder version's files"))?;
    String::from_utf8(f.buf().to_vec()).map_err(err)
}

pub fn read_game_files(wt: &str, paths: &[String]) -> Res<Vec<Option<String>>> {
    paths
        .iter()
        .map(|p| {
            if p.replace('\\', "/").to_ascii_lowercase().starts_with("gamedata/") {
                Ok(read_game_file(wt, p).ok())
            } else {
                read_ci(Path::new(wt), p)
            }
        })
        .collect()
}

pub fn read_flight_model(wt: &str, id: &str) -> Res<String> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')) {
        return Err(format!("Bad aircraft id {id}"));
    }
    read_game_file(wt, &format!("gamedata/flightmodels/{id}.blk"))
        .map_err(|_| format!("{id} isn't in this War Thunder version's aircraft files"))
}

pub fn game_version(wt: &str) -> Res<String> {
    let u = vromf(wt)?;
    match u.latest_version().map_err(err)? {
        Some(v) => Ok(v.to_string()),
        None => Err("aces.vromfs.bin has no version".into()),
    }
}

static GROUND: Mutex<Option<(PathBuf, SystemTime, Arc<Ground>)>> = Mutex::new(None);

fn ground(wt: &str, level: &str) -> Res<Arc<Ground>> {
    touch();
    let path = find_level(wt, level)?;
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).map_err(err)?;
    let mut g = GROUND.lock().unwrap();
    if let Some((p, m, gr)) = g.as_ref() {
        if *p == path && *m == mtime {
            return Ok(gr.clone());
        }
    }
    let gr = Arc::new(Ground::load(&path)?);
    *g = Some((path, mtime, gr.clone()));
    Ok(gr)
}

/// `[x0, z0, step, w, h, heights…]` as little-endian f32 bytes (what the map view reads).
pub fn level_ground(wt: &str, level: &str) -> Res<Vec<u8>> {
    let g = ground(wt, level)?;
    Ok(g.grid(1024).iter().flat_map(|v| v.to_le_bytes()).collect())
}

pub fn level_heights(wt: &str, level: &str, pts: &[(f64, f64)]) -> Res<Vec<f64>> {
    let g = ground(wt, level)?;
    let floor = g.floor();
    Ok(pts.iter().map(|&(x, z)| g.height(x as f32, z as f32).unwrap_or(floor) as f64).collect())
}
