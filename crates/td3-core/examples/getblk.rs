fn main(){let a:Vec<String>=std::env::args().collect();print!("{}",td3_core::game::read_game_file(&a[1],&a[2]).unwrap());}
