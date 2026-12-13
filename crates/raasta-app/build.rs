// The .exe embeds the app icon, version info and the administrator manifest. Explorer, the Start menu and the
// taskbar take the icon from the file.
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let assets = manifest.join("assets");
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_include_paths(vec![assets.clone()]);
    slint_build::compile_with_config("ui/app.slint", config).unwrap();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = assets.join("raasta.ico");
        println!("cargo:rerun-if-changed={}", icon.display());
        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon.to_str().unwrap())
            .set("ProductName", "Raasta")
            .set("FileDescription", "Raasta")
            .set("LegalCopyright", "GPL-3.0-or-later");
        // D3: the whole app runs elevated (WinDivert, ending a foreign engine, the logon task). Release builds only:
        // cargo links a bin's unit tests with the bin's resources, and tests must run without admin.
        if std::env::var("PROFILE").as_deref() == Ok("release") {
            res.set_manifest(
                r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
</assembly>"#,
            );
        }
        let embedded = res.compile();
        // CI (MSVC) has rc.exe; a local GNU toolchain without windres still builds, without the icon.
        if let Err(e) = embedded {
            println!("cargo:warning=no icon or version info in the exe: {e}");
        }
    }
}
