//! Exporta o sprite desenhado em código: `cargo run --bin export_sprite -- saida.png`
#[path = "../sprites.rs"]
#[allow(dead_code)]
mod sprites;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "pet_referencia.png".into());
    sprites::export_procedural(std::path::Path::new(&out)).expect("falha ao exportar");
    println!("{out}");
}
