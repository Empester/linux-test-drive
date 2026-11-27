fn rss() -> u64 { std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|l| l.starts_with("VmRSS")).unwrap().split_whitespace().nth(1).unwrap().parse().unwrap() }
fn main() {
    let wt = std::env::var("WT").unwrap();
    println!("start        {} MB", rss() / 1024);
    td3_core::game::game_version(&wt).unwrap();
    println!("after vromf  {} MB", rss() / 1024);
    td3_core::game::level_ground(&wt, "levels/air_afghan.bin").unwrap();
    println!("after afghan {} MB", rss() / 1024);
    td3_core::game::level_ground(&wt, "levels/Empester_Testdrive.bin").unwrap();
    println!("after custom {} MB", rss() / 1024);
}
