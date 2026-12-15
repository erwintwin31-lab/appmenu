//! Windows: the app icon inside appmenu.exe (Explorer, taskbar, shortcuts).
fn main() {
    println!("cargo:rerun-if-changed=assets/appmenu.ico");
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/appmenu.ico");
            res.set("ProductName", "Appmenu");
            res.set("FileDescription", "Appmenu");
            if let Err(e) = res.compile() {
                println!("cargo:warning=icon not embedded: {e}");
            }
        }
    }
}
