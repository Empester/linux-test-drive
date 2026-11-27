// cargo run --example heal -- <wt dir> <exe dir>   (what the app does at startup)
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = td3_core::Paths { data_dir: "/nonexistent".into(), exe_dir: a[2].clone().into() };
    for l in td3_core::backup::heal_install(&p, &a[1]) { println!("{l}"); }
}
