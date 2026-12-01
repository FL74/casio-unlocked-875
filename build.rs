fn main() {
    println!("cargo:rerun-if-changed=assets/windows/app.rc");
    println!("cargo:rerun-if-changed=assets/windows/app.manifest");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=payload");
    // Icon + admin manifest. Uses rc.exe on Windows, llvm-rc / windres when cross-building.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/windows/app.rc", embed_resource::NONE)
            .manifest_required()
            .expect("embedding the icon and admin manifest");
    }
}
