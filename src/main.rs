#![cfg_attr(not(test), windows_subsystem = "windows")]

mod level;
#[cfg(windows)]
mod native;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    native::run(level::Level::new(40))
}

#[cfg(not(windows))]
fn main() {
    // Só para permitir `cargo test` da lógica pura em outros sistemas.
    println!(
        "Este programa funciona apenas no Windows (máximo {}%).",
        level::Level::MAX
    );
}
