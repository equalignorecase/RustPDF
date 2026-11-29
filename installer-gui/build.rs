use flate2::write::GzEncoder;
use flate2::Compression;
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

fn compress_file(src: &Path, dst: &Path) -> io::Result<()> {
    let data = fs::read(src)?;
    let out_file = File::create(dst)?;
    let mut encoder = GzEncoder::new(out_file, Compression::best());
    encoder.write_all(&data)?;
    encoder.finish()?;
    Ok(())
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(embedded_payload)");
    println!("cargo:rerun-if-env-changed=RUSTPDF_VERSION");
    println!("cargo:rerun-if-changed=../target/release/rustpdf.exe");
    println!("cargo:rerun-if-changed=../lib/pdfium.dll");

    let version = env::var("RUSTPDF_VERSION").unwrap_or_else(|_| "1.0.0".to_string());
    println!("cargo:rustc-env=RUSTPDF_VERSION={}", version);

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let exe_dst = Path::new(&out_dir).join("rustpdf.exe.gz");
    let dll_dst = Path::new(&out_dir).join("pdfium.dll.gz");

    let exe_src = Path::new("../target/release/rustpdf.exe");
    let dll_src = Path::new("../lib/pdfium.dll");

    if exe_src.exists() && dll_src.exists() {
        compress_file(exe_src, &exe_dst).expect("failed to compress rustpdf.exe");
        compress_file(dll_src, &dll_dst).expect("failed to compress pdfium.dll");
        println!("cargo:rustc-cfg=embedded_payload");
    } else {
        // Empty placeholders for non-Windows UI preview builds
        fs::write(&exe_dst, b"").expect("failed to write placeholder");
        fs::write(&dll_dst, b"").expect("failed to write placeholder");
    }
}
