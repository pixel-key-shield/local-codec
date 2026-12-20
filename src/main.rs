// src/main.rs (pixel-key-shield) - default timeout 3720ms, retries=4
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
