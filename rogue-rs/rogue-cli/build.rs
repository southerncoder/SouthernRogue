//! Puts the program icon and name into the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=../assets/icon/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon/icon.ico");
        // Windows shows the description as the app name, for example in Task Manager.
        res.set("ProductName", "SouthernRogue");
        res.set("FileDescription", "SouthernRogue");
        // The game works without the icon, so a missing resource compiler is no reason to stop.
        if let Err(e) = res.compile() {
            println!("cargo:warning=building without a program icon: {e}");
        }
    }
}
