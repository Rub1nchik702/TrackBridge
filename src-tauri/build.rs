fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");
    println!("cargo:rerun-if-changed=icons/32x32.png");
    println!("cargo:rerun-if-changed=icons/128x128.png");
    println!("cargo:rerun-if-changed=TrackBridge.ico");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    let display = env!("CARGO_PKG_VERSION");
    println!("cargo:rustc-env=TRACKBRIDGE_VERSION={display}");
    tauri_build::build();
}
