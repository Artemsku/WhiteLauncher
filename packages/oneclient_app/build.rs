fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "WhiteLauncher");
        res.set("ProductName", "WhiteLauncher");
        res.set("FileDescription", "WhiteLauncher");
        res.set(
            "LegalCopyright",
            "© 2026 OneForAllLauncher contributors; original work © Polyfrost Inc.",
        );
        res.set("OriginalFilename", "WhiteLauncher.exe");
        res.set("InternalName", "WhiteLauncher");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Windows icon resource");
    }
}
