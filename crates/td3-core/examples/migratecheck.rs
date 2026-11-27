// cargo run --example migratecheck -- <data dir> <exe dir>   (run on a COPY of your data dir)
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = td3_core::Paths { data_dir: a[1].clone().into(), exe_dir: a[2].clone().into() };
    let t = std::time::Instant::now();
    println!("moved {:?} in {:?}", td3_core::net::migrate_legacy_previews(&p), t.elapsed());
    let s = td3_core::net::pictures_status(&p, false);
    println!("status dir={} done={:?}", s.dir, s.done);
    for k in td3_core::net::KINDS { println!("{k}: {}", std::fs::read_dir(p.previews_dir().join(k)).map(|r| r.count()).unwrap_or(0)); }
    println!("left in old folder: {}", std::fs::read_dir(p.legacy_previews_dir()).map(|r| r.count()).unwrap_or(0));
}
