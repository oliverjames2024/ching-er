//! Windows: embed the app icon and version info in the .exe (Explorer, taskbar, Alt+Tab).

fn main() {
    println!("cargo:rerun-if-changed=assets/icons/ching-er.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/ching-er.ico");
        res.set("ProductName", "Ching-er");
        res.set("FileDescription", "Ching-er");
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed the Windows icon: {e}");
        }
    }
}
