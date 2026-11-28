use anyhow::Result;
use std::path::PathBuf;
use pdfium_render::prelude::Pdfium;

pub fn get_pdfium_library_path() -> Result<PathBuf> {
    // Try paths inside the application bundle first (for .app bundles)
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(app_dir) = exe_path.parent() {
            // From .app/Contents/MacOS/ to .app/Contents/Resources/lib/
            let resources_lib_path = app_dir
                .parent()
                .unwrap_or(app_dir)
                .join("Resources")
                .join("lib")
                .join("libpdfium.dylib");

            if resources_lib_path.exists() {
                return Ok(resources_lib_path);
            }

            // From .app/Contents/MacOS/ to .app/Contents/Frameworks/ (fallback)
            let frameworks_path = app_dir
                .parent()
                .unwrap_or(app_dir)
                .join("Frameworks")
                .join("libpdfium.dylib");

            if frameworks_path.exists() {
                return Ok(frameworks_path);
            }

            // From .app/Contents/MacOS/ to .app/Contents/lib/ (legacy path)
            let lib_path = app_dir
                .parent()
                .unwrap_or(app_dir)
                .join("lib")
                .join("libpdfium.dylib");

            if lib_path.exists() {
                return Ok(lib_path);
            }
        }
    }

    // Development fallback: project lib/ directory
    let lib_path = PathBuf::from("lib").join(if cfg!(target_os = "macos") {
        "libpdfium.dylib"
    } else if cfg!(target_os = "windows") {
        "pdfium.dll"
    } else {
        "libpdfium.so"
    });

    if lib_path.exists() {
        Ok(lib_path)
    } else {
        Err(anyhow::anyhow!(
            "PDFium library not found. Please place the PDFium library in the lib/ directory."
        ))
    }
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
