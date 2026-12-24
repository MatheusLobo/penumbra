use embed_manifest::{embed_manifest, new_manifest};

fn main() {
    // O manifesto padrão declara DPI PerMonitorV2 e os controles visuais modernos.
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest(new_manifest("Penumbra")).expect("falha ao embutir o manifesto");
        winresource::WindowsResource::new()
            .set_icon_with_id("assets/penumbra.ico", "1")
            .compile()
            .expect("falha ao embutir o ícone");
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/penumbra.ico");
}
