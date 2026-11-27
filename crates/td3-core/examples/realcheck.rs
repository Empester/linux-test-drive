use td3_core::{game, terrain};
fn main() {
    let wt = std::env::var("WT").unwrap();
    let t = std::time::Instant::now();
    println!("game_version: {:?} ({:?})", game::game_version(&wt), t.elapsed());
    for (name, f) in [("fm ef_2000_aesa", game::read_flight_model(&wt, "ef_2000_aesa")), ("fm f_16c_block_50", game::read_flight_model(&wt, "f_16c_block_50")), ("fm bad", game::read_flight_model(&wt, "no_such_plane"))] {
        match f { Ok(s) => println!("{name}: {} bytes, starts {:?}", s.len(), s.lines().next()), Err(e) => println!("{name}: ERR {e}") }
    }
    for p in ["gamedata/units/tankmodels/ussr_t_90m_arena_m.blk", "gamedata/sensors/an_aps_54a.blk", "gamedata/flightmodels/fm/ef_2000_aesa.blk", "gamedata/weapons/rocketguns/130mm_9m120_rocket_launcher.blk"] {
        match game::read_game_file(&wt, p) { Ok(s) => println!("{p}: {} bytes", s.len()), Err(e) => println!("{p}: ERR {e}") }
    }
    let t = std::time::Instant::now();
    let (mut ok, mut none, mut bad) = (0, vec![], vec![]);
    let mut names: Vec<_> = std::fs::read_dir(format!("{wt}/levels")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".bin")).collect();
    names.sort();
    for n in &names {
        match game::level_ground(&wt, &format!("levels/{n}")) {
            Ok(b) => { ok += 1; assert!(b.len() >= 20); }
            Err(e) if e == "No Ground in This Level" => none.push(n.clone()),
            Err(e) => bad.push((n.clone(), e)),
        }
    }
    println!("levels: {} total, {ok} ok, {} no-ground, {} errors in {:?}", names.len(), none.len(), bad.len(), t.elapsed());
    println!("no-ground sample: {:?}", &none[..none.len().min(8)]);
    for b in bad.iter().take(10) { println!("ERR {:?}", b); }
    let _ = terrain::find_level;
}
