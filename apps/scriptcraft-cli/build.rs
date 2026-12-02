//! Windows only: embed version info (VERSIONINFO) and application manifest (`asInvoker`) into
//! `scriptcraft-cli.exe`.
//!
//! On every other target this does nothing. A missing resource compiler is a warning unless
//! `SCRIPTCRAFT_REQUIRE_WINRES=1` is set (as in Windows release builds).

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="1.0.0.0" processorArchitecture="*" name="NoJuanNobody.ScriptCraft.CLI" type="win32"/>
  <description>ScriptCraft command line and MCP server</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
</assembly>
"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=SCRIPTCRAFT_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set("ProductName", "ScriptCraft")
        .set("FileDescription", "ScriptCraft command line and MCP server")
        .set("CompanyName", "ScriptCraft Contributors")
        .set("LegalCopyright", "Copyright (c) ScriptCraft Contributors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "scriptcraft-cli.exe")
        .set("InternalName", "scriptcraft-cli")
        .set_manifest(MANIFEST);

    if let Err(e) = res.compile() {
        if std::env::var_os("SCRIPTCRAFT_REQUIRE_WINRES").is_some() {
            eprintln!("embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=scriptcraft-cli.exe built without version resources: {e}");
    }
}
