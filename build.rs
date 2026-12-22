// Embed app icon on Windows builds.
// Invoked automatically by Cargo via build.rs.
//
// Expects windows/app.ico to exist.  Run scripts/generate-icons.sh to
// create it from icons/app-icon.svg, or let CI generate it.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let ico = std::path::PathBuf::from("windows/app.ico");
    if ico.exists() {
        winres::WindowsResource::new()
            .set_icon(ico.to_str().unwrap())
            .compile()
            .expect("failed to compile Windows resources");
    }
}
