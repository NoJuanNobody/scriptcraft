//! Windows only: embed the app icon, version info (VERSIONINFO), and application manifest
//! (`asInvoker`) into `scriptcraft.exe`, so Windows Explorer, SmartScreen, and antivirus scanners
//! see proper PE metadata instead of an anonymous console binary.
//!
//! On every other target this does nothing. A missing resource compiler is a warning so a
//! cross-compile from macOS or Linux still links, unless `SCRIPTCRAFT_REQUIRE_WINRES=1` turns it
//! into an error (set in Windows release builds).

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::path::PathBuf;

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="1.0.0.0" processorArchitecture="*" name="NoJuanNobody.ScriptCraft" type="win32"/>
  <description>ScriptCraft screenwriting application</description>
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

/// Render the 64x64 clapperboard-page icon into a standard Windows 32-bit BGRA `.ico` buffer.
fn build_icon_ico() -> Vec<u8> {
    const N: usize = 64;
    let xor_size = N * N * 4;
    let and_row = N / 8; // 8 bytes (multiple of 4)
    let and_size = N * and_row;
    let image_size = 40 + xor_size + and_size;

    let mut out = Vec::with_capacity(6 + 16 + image_size);
    // ICONDIR
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    // ICONDIRENTRY
    out.push(N as u8);
    out.push(N as u8);
    out.push(0);
    out.push(0);
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&(image_size as u32).to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());
    // BITMAPINFOHEADER
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(N as i32).to_le_bytes());
    out.extend_from_slice(&((N * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&((xor_size + and_size) as u32).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    // XOR mask: bottom-up BGRA
    for y in (0..N).rev() {
        for x in 0..N {
            let inside = (10..54).contains(&x) && (6..58).contains(&y);
            let stripe = inside && (6..18).contains(&y);
            let line = inside && y > 24 && y % 7 == 0 && (16..48).contains(&x);
            let [r, g, b, a]: [u8; 4] = if stripe {
                if ((x + 64 - y) / 6) % 2 == 0 { [0x1e, 0x20, 0x26, 255] } else { [0xf2, 0xf2, 0xf2, 255] }
            } else if line {
                [0x3b, 0x5b, 0xdb, 255]
            } else if inside {
                [0xfb, 0xfb, 0xfb, 255]
            } else {
                [0, 0, 0, 0]
            };
            out.extend_from_slice(&[b, g, r, a]);
        }
    }
    // AND mask: bottom-up 1bpp (1 = transparent)
    for y in (0..N).rev() {
        for byte_idx in 0..and_row {
            let mut byte = 0u8;
            for bit in 0..8 {
                let x = byte_idx * 8 + bit;
                let inside = (10..54).contains(&x) && (6..58).contains(&y);
                if !inside {
                    byte |= 1 << (7 - bit);
                }
            }
            out.push(byte);
        }
    }
    out
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=SCRIPTCRAFT_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        let ico_path = PathBuf::from(out_dir).join("scriptcraft.ico");
        if std::fs::write(&ico_path, build_icon_ico()).is_ok()
            && let Some(path_str) = ico_path.to_str()
        {
            res.set_icon(path_str);
        }
    }
    res.set("ProductName", "ScriptCraft")
        .set("FileDescription", "ScriptCraft screenwriting application")
        .set("CompanyName", "ScriptCraft Contributors")
        .set("LegalCopyright", "Copyright (c) ScriptCraft Contributors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "scriptcraft.exe")
        .set("InternalName", "scriptcraft")
        .set_manifest(MANIFEST);

    if let Err(e) = res.compile() {
        if std::env::var_os("SCRIPTCRAFT_REQUIRE_WINRES").is_some() {
            eprintln!("embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=scriptcraft.exe built without icon/version resources: {e}");
    }
}
