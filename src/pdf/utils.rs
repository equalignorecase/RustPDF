use anyhow::Result;
use std::path::PathBuf;
use pdfium_render::prelude::Pdfium;

fn pdfium_lib_filename() -> &'static str {
    if cfg!(target_os = "macos") {
        "libpdfium.dylib"
    } else if cfg!(target_os = "windows") {
        "pdfium.dll"
    } else {
        "libpdfium.so"
    }
}

pub fn get_pdfium_library_path() -> Result<PathBuf> {
    let lib_name = pdfium_lib_filename();

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            // 1. Directly next to the executable (standard Windows / portable layout)
            let beside_exe = exe_dir.join(lib_name);
            if beside_exe.exists() {
                return Ok(beside_exe);
            }

            // 2. In lib/ next to the executable
            let exe_lib = exe_dir.join("lib").join(lib_name);
            if exe_lib.exists() {
                return Ok(exe_lib);
            }

            // 3. macOS .app bundle paths (.app/Contents/MacOS -> Contents/Resources/lib, Frameworks, lib)
            if cfg!(target_os = "macos") {
                if let Some(contents_dir) = exe_dir.parent() {
                    for candidate in [
                        contents_dir.join("Resources").join("lib").join(lib_name),
                        contents_dir.join("Frameworks").join(lib_name),
                        contents_dir.join("lib").join(lib_name),
                    ] {
                        if candidate.exists() {
                            return Ok(candidate);
                        }
                    }
                }
            }
        }
    }

    // 4. Development fallback: ./lib/<lib_name>
    let dev_lib_path = PathBuf::from("lib").join(lib_name);
    if dev_lib_path.exists() {
        return Ok(dev_lib_path);
    }

    Err(anyhow::anyhow!(
        "PDFium library ({}) not found. Place it in the lib/ directory or next to the executable.",
        lib_name
    ))
}

pub fn get_pdf_info(pdf_path: &str) -> Result<(usize, String)> {
    let library_path = get_pdfium_library_path()?;
    let pdfium = Pdfium::new(
        Pdfium::bind_to_library(library_path)?
    );

    let document = pdfium.load_pdf_from_file(pdf_path, None)?;
    let page_count = document.pages().len();
    let title = "Unknown PDF".to_string(); // Metadata API needs investigation

    Ok((page_count.into(), title))
}
