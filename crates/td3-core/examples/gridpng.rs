use td3_core::terrain::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = Ground::load(std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let v = g.grid(1024);
    let (w, h) = (v[3] as usize, v[4] as usize);
    println!("grid {w}x{h} step {} origin ({}, {}) in {:?}", v[2], v[0], v[1], t.elapsed());
    let d = &v[5..];
    let (mn, mx) = d.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    println!("heights {mn:.1}..{mx:.1}");
    let mut px = vec![];
    for j in (0..h).rev() { for i in 0..w { px.push(((d[j * w + i] - mn) / (mx - mn).max(1.0) * 255.0) as u8); } }
    std::fs::write(&a[2], [format!("P5 {w} {h} 255\n").as_bytes(), &px].concat()).unwrap();
}
