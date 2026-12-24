use embed_manifest::{embed_manifest, new_manifest};

fn main() {
    // O manifesto padrão declara DPI PerMonitorV2 e os controles visuais modernos.
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest(new_manifest("ScreenDimmer")).expect("falha ao embutir o manifesto");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
