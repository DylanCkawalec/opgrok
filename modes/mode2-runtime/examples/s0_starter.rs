//! Write the S0 starter app definition to a folder: `cargo run -p opgrok-mode2-runtime --example s0_starter -- <dir> <app>`.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(a.get(1).expect("dir"));
    let app = a.get(2).map(String::as_str).unwrap_or("starter");
    opgrok_mode2_runtime::s0::starter::write_all(&dir, app).expect("write starter");
    println!("wrote starter app `{app}` to {}", dir.display());
}
