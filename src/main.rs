#![cfg_attr(not(test), windows_subsystem = "windows")]
// Fora do Windows só a lógica pura é compilada, para poder testá-la.
#![cfg_attr(not(windows), allow(dead_code))]

mod geometry;
mod level;
#[cfg(windows)]
mod native;
mod settings;
mod texts;
mod vision;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    native::run()
}

#[cfg(not(windows))]
fn main() {
    println!("O Penumbra funciona apenas no Windows.");
}
