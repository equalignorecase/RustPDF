use anyhow::{anyhow, Result};
use base64::Engine;
use pdfium_render::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::pdf::get_pdfium_library_path;
use crate::types::{PendingEdits, RotationAngle, SystemFont};

/// Scan installed TrueType (.ttf) fonts on the local machine.
pub fn list_system_ttf_fonts() -> Vec<SystemFont> {
    let mut dirs_to_scan: Vec<PathBuf> = Vec::new();

    if let Some(home) = dirs::home_dir() {
        dirs_to_scan.push(home.join("Library/Fonts"));
        dirs_to_scan.push(home.join(".local/share/fonts"));
        dirs_to_scan.push(home.join("AppData/Local/Microsoft/Windows/Fonts"));
    }
    dirs_to_scan.push(PathBuf::from("/Library/Fonts"));
    dirs_to_scan.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
    dirs_to_scan.push(PathBuf::from("/System/Library/Fonts"));
    dirs_to_scan.push(PathBuf::from("/usr/share/fonts/truetype"));
    dirs_to_scan.push(PathBuf::from("C:\\Windows\\Fonts"));

    let mut seen = HashSet::new();
    let mut fonts = Vec::new();

    for dir in dirs_to_scan {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let is_ttf = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("ttf"))
                        .unwrap_or(false);
                    if is_ttf {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            let name = stem.to_string();
                            let key = name.to_lowercase();
                            if seen.insert(key) {
                                fonts.push(SystemFont {
                                    name,
                                    path: path.to_string_lossy().to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    fonts.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    fonts
}

/// Locate a system TrueType font that supports both Thai and Latin glyphs.
pub fn find_thai_ttf_font() -> Option<PathBuf> {
    let candidates = [
        "/System/Library/Fonts/Supplemental/Sathu.ttf",
        "/System/Library/Fonts/Supplemental/Ayuthaya.ttf",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/System/Library/Fonts/Supplemental/Silom.ttf",
        "/System/Library/Fonts/Supplemental/Krungthep.ttf",
        "/usr/share/fonts/truetype/tlwg/Garuda.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf",
        "C:\\Windows\\Fonts\\LeelawUI.ttf",
        "C:\\Windows\\Fonts\\tahoma.ttf",
        "C:\\Windows\\Fonts\\angsau.ttf",
    ];
    candidates.iter().map(PathBuf::from).find(|p| p.exists())
}

pub fn parse_hex_color(hex: &str, alpha: u8) -> PdfColor {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return PdfColor::new(r, g, b, alpha);
        }
    }
    PdfColor::new(15, 23, 42, alpha)
}

fn combine_rotation(existing: PdfPageRenderRotation, added: RotationAngle) -> PdfPageRenderRotation {
    let base_deg = match existing {
        PdfPageRenderRotation::None => 0,
        PdfPageRenderRotation::Degrees90 => 90,
        PdfPageRenderRotation::Degrees180 => 180,
        PdfPageRenderRotation::Degrees270 => 270,
    };
    let add_deg = match added {
        RotationAngle::None => 0,
        RotationAngle::Rotate90 => 90,
        RotationAngle::Rotate180 => 180,
        RotationAngle::Rotate270 => 270,
    };
    match (base_deg + add_deg) % 360 {
        90 => PdfPageRenderRotation::Degrees90,
        180 => PdfPageRenderRotation::Degrees180,
        270 => PdfPageRenderRotation::Degrees270,
        _ => PdfPageRenderRotation::None,
    }
}

/// Parse a 1-based page range string such as "1-3, 5, 7-8" into 0-based page indices.
pub fn parse_page_range(spec: &str, total_pages: usize) -> Result<Vec<usize>> {
    if total_pages == 0 {
        return Err(anyhow!("Document has no pages"));
    }
    let mut indices = Vec::new();
    for part in spec.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((start_s, end_s)) = trimmed.split_once('-') {
            let start: usize = start_s.trim().parse().map_err(|_| anyhow!("Invalid page number: {}", start_s))?;
            let end: usize = end_s.trim().parse().map_err(|_| anyhow!("Invalid page number: {}", end_s))?;
            if start == 0 || end == 0 || start > end || end > total_pages {
                return Err(anyhow!("Page range out of bounds: {} (1..={})", trimmed, total_pages));
            }
            for p in start..=end {
                indices.push(p - 1);
            }
        } else {
            let page_num: usize = trimmed.parse().map_err(|_| anyhow!("Invalid page number: {}", trimmed))?;
            if page_num == 0 || page_num > total_pages {
                return Err(anyhow!("Page number out of bounds: {} (1..={})", page_num, total_pages));
            }
            indices.push(page_num - 1);
        }
    }
    if indices.is_empty() {
        return Err(anyhow!("No pages specified"));
    }
    Ok(indices)
}

/// Load a PNG/JPG image from disk and encode a base64 data URL for live preview overlays.
pub fn load_image_preview_data_url(image_path: &str) -> Result<String> {
    let img = image::open(image_path)?;
    let resized = if img.width() > 600 {
        img.resize(600, 600, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let rgba = resized.to_rgba8();
    let mut png_bytes = Vec::new();
    {
        use image::ImageEncoder;
        let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
        encoder.write_image(&rgba, rgba.width(), rgba.height(), image::ExtendedColorType::Rgba8)?;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
    Ok(format!("data:image/png;base64,{}", b64))
}

fn build_edited_document<'a>(
    pdfium: &'a Pdfium,
    source_path: &str,
    edits: &PendingEdits,
) -> Result<PdfDocument<'a>> {
    let source_doc = pdfium.load_pdf_from_file(source_path, None)?;
    let src_len = source_doc.pages().len() as usize;

    let order: Vec<usize> = if edits.page_order.is_empty() {
        (0..src_len).collect()
    } else {
        edits.page_order.iter().copied().filter(|&i| i < src_len).collect()
    };

    if order.is_empty() {
        return Err(anyhow!("Cannot save a PDF with 0 pages"));
    }

    let mut dest_doc = pdfium.create_new_pdf()?;

    // Copy pages in requested order
    for (dest_idx, &src_idx) in order.iter().enumerate() {
        dest_doc
            .pages_mut()
            .copy_page_from_document(&source_doc, src_idx as u16, dest_idx as u16)?;
    }

    // Pre-load unique TrueType fonts referenced by text annotations (plus a default fallback)
    let mut font_cache: HashMap<String, PdfFontToken> = HashMap::new();
    let default_font_token = if !edits.texts.is_empty() {
        for txt in &edits.texts {
            if let Some(ref path_str) = txt.font_path {
                if !font_cache.contains_key(path_str) {
                    if let Ok(token) = dest_doc.fonts_mut().load_true_type_from_file(path_str, true) {
                        font_cache.insert(path_str.clone(), token);
                    }
                }
            }
        }
        let fallback = find_thai_ttf_font().and_then(|font_path| {
            dest_doc
                .fonts_mut()
                .load_true_type_from_file(&font_path, true)
                .ok()
        });
        Some(fallback.unwrap_or_else(|| dest_doc.fonts_mut().helvetica()))
    } else {
        None
    };

    // Apply per-page edits (rotations, highlights, images, text boxes)
    for (dest_idx, &src_idx) in order.iter().enumerate() {
        let mut page = dest_doc.pages_mut().get(dest_idx as u16)?;

        if let Some(&added_rot) = edits.rotations.get(&src_idx) {
            if added_rot != RotationAngle::None {
                let current_rot = page.rotation().unwrap_or(PdfPageRenderRotation::None);
                page.set_rotation(combine_rotation(current_rot, added_rot));
            }
        }

        let page_w = page.width().value;
        let page_h = page.height().value;

        // 1. Highlights (rendered underneath text/images)
        for hl in edits.highlights.iter().filter(|h| h.page_index == src_idx) {
            let left = hl.x * page_w;
            let right = ((hl.x + hl.width).min(1.0)) * page_w;
            let top = (1.0 - hl.y) * page_h;
            let bottom = ((1.0 - hl.y - hl.height).max(0.0)) * page_h;
            let rect = PdfRect::new(
                PdfPoints::new(bottom),
                PdfPoints::new(left),
                PdfPoints::new(top),
                PdfPoints::new(right),
            );
            let fill = parse_hex_color(&hl.color_hex, 95);
            let path_obj = PdfPagePathObject::new_rect(&dest_doc, rect, None, None, Some(fill))?;
            page.objects_mut().add_path_object(path_obj)?;
        }

        // 2. Images / Signatures
        for img_ann in edits.images.iter().filter(|im| im.page_index == src_idx) {
            let dyn_img = image::open(&img_ann.image_path)?;
            let target_w = PdfPoints::new((img_ann.width * page_w).max(12.0));
            let aspect = dyn_img.height() as f32 / dyn_img.width().max(1) as f32;
            let target_h = target_w.value * aspect;

            let mut img_obj = PdfPageImageObject::new_with_width(&dest_doc, &dyn_img, target_w)?;
            let pdf_x = img_ann.x * page_w;
            let pdf_y = ((1.0 - img_ann.y) * page_h - target_h).max(0.0);
            img_obj.translate(PdfPoints::new(pdf_x), PdfPoints::new(pdf_y))?;
            page.objects_mut().add_image_object(img_obj)?;
        }

        // 3. Text Boxes (supports per-box system TrueType CID fonts for Thai + English)
        for txt in edits.texts.iter().filter(|t| t.page_index == src_idx) {
            let color = parse_hex_color(&txt.color_hex, 255);
            let line_height = txt.font_size * 1.25;
            let font_token = txt
                .font_path
                .as_ref()
                .and_then(|p| font_cache.get(p).copied())
                .or(default_font_token)
                .expect("text font loaded when texts non-empty");
            for (line_idx, line) in txt.text.lines().enumerate() {
                if line.is_empty() {
                    continue;
                }
                let mut text_obj = PdfPageTextObject::new(
                    &dest_doc,
                    line,
                    font_token,
                    PdfPoints::new(txt.font_size),
                )?;
                text_obj.set_fill_color(color)?;
                let pdf_x = txt.x * page_w;
                let pdf_y = ((1.0 - txt.y) * page_h - txt.font_size - (line_idx as f32 * line_height)).max(4.0);
                text_obj.translate(PdfPoints::new(pdf_x), PdfPoints::new(pdf_y))?;
                page.objects_mut().add_text_object(text_obj)?;
            }
        }
    }

    Ok(dest_doc)
}

fn save_document_atomically(doc: &PdfDocument, output_path: &str) -> Result<()> {
    let out = Path::new(output_path);
    let tmp_path = out.with_extension("pdf.tmp");
    doc.save_to_file(&tmp_path)?;

    #[cfg(target_os = "windows")]
    {
        if out.exists() {
            let bak_path = out.with_extension("pdf.bak");
            let _ = std::fs::remove_file(&bak_path);
            std::fs::rename(out, &bak_path)?;
            if let Err(e) = std::fs::rename(&tmp_path, out) {
                // Restore original file if moving temp into place fails
                let _ = std::fs::rename(&bak_path, out);
                let _ = std::fs::remove_file(&tmp_path);
                return Err(e.into());
            }
            let _ = std::fs::remove_file(&bak_path);
        } else {
            std::fs::rename(&tmp_path, out)?;
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        std::fs::rename(&tmp_path, out)?;
    }

    Ok(())
}

/// Save all pending edits (page order, deletions, rotations, highlights, images, text boxes) to a PDF file.
pub fn save_edited_pdf(source_path: &str, output_path: &str, edits: &PendingEdits) -> Result<()> {
    let library_path = get_pdfium_library_path()?;
    let pdfium = Pdfium::new(Pdfium::bind_to_library(library_path)?);
    let dest_doc = build_edited_document(&pdfium, source_path, edits)?;
    save_document_atomically(&dest_doc, output_path)?;
    Ok(())
}

/// Merge another PDF file to the end of the current (optionally edited) PDF and save to `output_path`.
pub fn merge_pdf_files(
    source_path: &str,
    append_path: &str,
    output_path: &str,
    edits: &PendingEdits,
) -> Result<usize> {
    let library_path = get_pdfium_library_path()?;
    let pdfium = Pdfium::new(Pdfium::bind_to_library(library_path)?);
    let mut dest_doc = build_edited_document(&pdfium, source_path, edits)?;
    let append_doc = pdfium.load_pdf_from_file(append_path, None)?;

    let append_len = append_doc.pages().len() as usize;
    let base_len = dest_doc.pages().len() as usize;

    for idx in 0..append_len {
        dest_doc
            .pages_mut()
            .copy_page_from_document(&append_doc, idx as u16, (base_len + idx) as u16)?;
    }

    let total = dest_doc.pages().len() as usize;
    save_document_atomically(&dest_doc, output_path)?;
    Ok(total)
}

/// Extract specified 1-based page ranges (e.g. "1-3, 5") from `source_path` into `output_path`.
pub fn extract_pdf_pages(source_path: &str, page_range: &str, output_path: &str) -> Result<usize> {
    let library_path = get_pdfium_library_path()?;
    let pdfium = Pdfium::new(Pdfium::bind_to_library(library_path)?);
    let source_doc = pdfium.load_pdf_from_file(source_path, None)?;
    let total_pages = source_doc.pages().len() as usize;
    let indices = parse_page_range(page_range, total_pages)?;

    let mut dest_doc = pdfium.create_new_pdf()?;
    for (dest_idx, &src_idx) in indices.iter().enumerate() {
        dest_doc
            .pages_mut()
            .copy_page_from_document(&source_doc, src_idx as u16, dest_idx as u16)?;
    }

    save_document_atomically(&dest_doc, output_path)?;
    Ok(indices.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_page_range_valid_and_invalid() {
        assert_eq!(parse_page_range("1, 3-5, 2", 6).unwrap(), vec![0, 2, 3, 4, 1]);
        assert_eq!(parse_page_range("2-2", 5).unwrap(), vec![1]);
        assert!(parse_page_range("0", 5).is_err());
        assert!(parse_page_range("4-2", 5).is_err());
        assert!(parse_page_range("6", 5).is_err());
        assert!(parse_page_range("", 5).is_err());
    }

    #[test]
    fn parse_hex_color_works() {
        let c = parse_hex_color("#2563EB", 200);
        assert_eq!(c.red(), 0x25);
        assert_eq!(c.green(), 0x63);
        assert_eq!(c.blue(), 0xEB);
        assert_eq!(c.alpha(), 200);
    }

    #[test]
    fn pdfium_create_edit_and_save_roundtrip() {
        // Integration test using local lib/libpdfium.dylib if present
        let lib_path = match get_pdfium_library_path() {
            Ok(p) => p,
            Err(_) => return,
        };
        let tmp_dir = std::env::temp_dir().join("rustpdf_editor_test");
        let _ = std::fs::create_dir_all(&tmp_dir);
        let src_pdf = tmp_dir.join("src.pdf");
        let out_pdf = tmp_dir.join("out.pdf");
        let extract_pdf = tmp_dir.join("extract.pdf");

        {
            let pdfium = Pdfium::new(Pdfium::bind_to_library(&lib_path).unwrap());
            let mut doc = pdfium.create_new_pdf().unwrap();
            doc.pages_mut().create_page_at_end(PdfPagePaperSize::a4()).unwrap();
            doc.pages_mut().create_page_at_end(PdfPagePaperSize::a4()).unwrap();
            doc.save_to_file(&src_pdf).unwrap();
        }

        // Apply page reorder + rotation + highlight + Thai/English text
        let mut edits = PendingEdits {
            page_order: vec![1, 0],
            ..Default::default()
        };
        edits.rotations.insert(1, RotationAngle::Rotate90);
        edits.highlights.push(crate::types::HighlightAnnotation {
            id: "h1".into(),
            page_index: 1,
            x: 0.1,
            y: 0.2,
            width: 0.3,
            height: 0.04,
            color_hex: "#FACC15".into(),
        });
        edits.texts.push(crate::types::TextAnnotation {
            id: "t1".into(),
            page_index: 0,
            x: 0.15,
            y: 0.15,
            text: "Hello สวัสดี RustPDF".into(),
            font_size: 16.0,
            color_hex: "#0F172A".into(),
            font_name: "Sathu".into(),
            font_path: find_thai_ttf_font().map(|p| p.to_string_lossy().to_string()),
        });

        assert!(!list_system_ttf_fonts().is_empty());

        save_edited_pdf(src_pdf.to_str().unwrap(), out_pdf.to_str().unwrap(), &edits).unwrap();
        {
            let pdfium = Pdfium::new(Pdfium::bind_to_library(&lib_path).unwrap());
            let saved = pdfium.load_pdf_from_file(&out_pdf, None).unwrap();
            assert_eq!(saved.pages().len(), 2);
        }

        // Test page extraction
        let extracted_count = extract_pdf_pages(out_pdf.to_str().unwrap(), "1", extract_pdf.to_str().unwrap()).unwrap();
        assert_eq!(extracted_count, 1);

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
