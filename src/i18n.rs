use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Th,
}

impl Language {
    pub fn as_code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Th => "th",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "th" => Language::Th,
            _ => Language::En,
        }
    }

    pub fn t(self) -> Translations {
        match self {
            Language::En => EN,
            Language::Th => TH,
        }
    }

    pub fn pages_loading(self, loaded: usize, total: usize) -> String {
        match self {
            Language::En => format!("{}/{} pages", loaded, total),
            Language::Th => format!("โหลด {}/{} หน้า", loaded, total),
        }
    }

    pub fn pages_loaded(self, total: usize) -> String {
        match self {
            Language::En => format!("{} pages", total),
            Language::Th => format!("{} หน้า", total),
        }
    }

    pub fn page_label(self, page_num: usize) -> String {
        match self {
            Language::En => format!("Page {}", page_num),
            Language::Th => format!("หน้า {}", page_num),
        }
    }

    pub fn remaining_pages(self, remaining: usize) -> String {
        match self {
            Language::En => format!("Rendering {} remaining pages...", remaining),
            Language::Th => format!("กำลังเรนเดอร์อีก {} หน้า...", remaining),
        }
    }

    pub fn recent_files_title(self, count: usize) -> String {
        match self {
            Language::En => format!("Recent Files ({})", count),
            Language::Th => format!("ไฟล์ล่าสุด ({})", count),
        }
    }

    pub fn last_opened(self, ts: &str) -> String {
        match self {
            Language::En => format!("Last opened: {}", ts),
            Language::Th => format!("เปิดล่าสุด: {}", ts),
        }
    }

    pub fn bookmarks_title(self, count: usize) -> String {
        match self {
            Language::En => format!("Bookmarks ({})", count),
            Language::Th => format!("บุ๊กมาร์ก ({})", count),
        }
    }

    pub fn bookmark_page_progress(self, page_num: usize, total: usize, pct: u32) -> String {
        match self {
            Language::En => format!("Page {} of {} ({}%)", page_num, total, pct),
            Language::Th => format!("หน้า {} จาก {} ({}%)", page_num, total, pct),
        }
    }

    pub fn last_read(self, ts: &str) -> String {
        match self {
            Language::En => format!("Last read: {}", ts),
            Language::Th => format!("อ่านล่าสุด: {}", ts),
        }
    }

    pub fn go_to_page(self, page_num: usize) -> String {
        match self {
            Language::En => format!("Go to P.{}", page_num),
            Language::Th => format!("ไปหน้า {}", page_num),
        }
    }

    pub fn markers_title(self, count: usize) -> String {
        match self {
            Language::En => format!("Position Markers ({})", count),
            Language::Th => format!("หมุดตำแหน่ง ({})", count),
        }
    }

    pub fn marker_page_title(self, page_num: usize) -> String {
        match self {
            Language::En => format!("Page {} Marker", page_num),
            Language::Th => format!("หมุดหน้า {}", page_num),
        }
    }

    pub fn marker_position(self, x_pct: f32, y_pct: f32) -> String {
        match self {
            Language::En => format!("Position: X {:.1}%, Y {:.1}%", x_pct, y_pct),
            Language::Th => format!("ตำแหน่ง: X {:.1}%, Y {:.1}%", x_pct, y_pct),
        }
    }

    pub fn created_at(self, ts: &str) -> String {
        match self {
            Language::En => format!("Created: {}", ts),
            Language::Th => format!("สร้างเมื่อ: {}", ts),
        }
    }
}

pub struct Translations {
    // Toolbar
    pub bookmarks_btn: &'static str,
    pub marker_mode_on: &'static str,
    pub marker_mode_off: &'static str,
    pub markers_btn: &'static str,
    pub recent_files_btn: &'static str,
    pub open_pdf_btn: &'static str,
    pub file_dialog_title: &'static str,
    pub rotate_all_btn: &'static str,
    pub close_btn: &'static str,
    pub language_title: &'static str,
    pub switch_to_dark: &'static str,
    pub switch_to_light: &'static str,
    pub zoom_out: &'static str,
    pub zoom_in: &'static str,
    pub zoom_reset: &'static str,
    pub rotate_page_title: &'static str,
    pub bookmark_page_title: &'static str,

    // PDF status & welcome
    pub pdf_load_failed: &'static str,
    pub pdf_not_selected: &'static str,
    pub welcome_title: &'static str,
    pub welcome_open_hint: &'static str,
    pub marker_delete_tooltip: &'static str,

    // Recent files popup
    pub recent_files_empty: &'static str,
    pub file_not_found: &'static str,

    // Bookmarks popup
    pub bookmarks_empty: &'static str,

    // Markers popup
    pub markers_empty: &'static str,
    pub marker_click_to_jump: &'static str,
    pub delete_btn: &'static str,

    // PDF Editor
    pub edit_btn: &'static str,
    pub tool_text: &'static str,
    pub tool_highlight: &'static str,
    pub tool_image: &'static str,
    pub text_input_placeholder: &'static str,
    pub choose_image_btn: &'static str,
    pub merge_pdf_btn: &'static str,
    pub extract_pages_btn: &'static str,
    pub save_btn: &'static str,
    pub save_as_btn: &'static str,
    pub reset_edits_btn: &'static str,
    pub move_page_up: &'static str,
    pub move_page_down: &'static str,
    pub delete_page_title: &'static str,
    pub click_page_to_place: &'static str,
    pub extract_modal_title: &'static str,
    pub extract_range_label: &'static str,
    pub extract_range_placeholder: &'static str,
    pub extract_confirm_btn: &'static str,
    pub save_dialog_title: &'static str,
    pub merge_dialog_title: &'static str,
    pub image_dialog_title: &'static str,
    pub saved_toast: &'static str,
    pub merged_toast: &'static str,
    pub extracted_toast: &'static str,
    pub unsaved_badge: &'static str,

    // Drag & Drop
    pub drop_pdf_title: &'static str,
    pub drop_pdf_hint: &'static str,
    pub drop_pdf_only_error: &'static str,
}

const EN: Translations = Translations {
    bookmarks_btn: "Bookmarks",
    marker_mode_on: "Marker: ON",
    marker_mode_off: "Marker",
    markers_btn: "Markers",
    recent_files_btn: "Recent",
    open_pdf_btn: "Open PDF",
    file_dialog_title: "Select a PDF file",
    rotate_all_btn: "Rotate All",
    close_btn: "Close",
    language_title: "Language",
    switch_to_dark: "Switch to dark mode",
    switch_to_light: "Switch to light mode",
    zoom_out: "Zoom out",
    zoom_in: "Zoom in",
    zoom_reset: "Reset zoom",
    rotate_page_title: "Rotate page 90°",
    bookmark_page_title: "Toggle bookmark on this page",

    pdf_load_failed: "Failed to load PDF",
    pdf_not_selected: "No PDF file selected",
    welcome_title: "RustPDF",
    welcome_open_hint: "Open a PDF document to start reading, bookmarking, and placing position markers.",
    marker_delete_tooltip: "Click to remove marker",

    recent_files_empty: "No recent files yet.\nOpen a PDF document to build your history.",
    file_not_found: "File not found",

    bookmarks_empty: "No bookmarks yet.\nOpen a PDF and click the bookmark icon on any page.",

    markers_empty: "No position markers yet.\nEnable Marker mode and click anywhere on a PDF page.",
    marker_click_to_jump: "Click to jump to page",
    delete_btn: "Delete",

    edit_btn: "Edit",
    tool_text: "Text",
    tool_highlight: "Highlight",
    tool_image: "Image",
    text_input_placeholder: "Type text (EN / ไทย)...",
    choose_image_btn: "Choose Image",
    merge_pdf_btn: "Merge",
    extract_pages_btn: "Extract",
    save_btn: "Save",
    save_as_btn: "Save As",
    reset_edits_btn: "Reset",
    move_page_up: "Move page up",
    move_page_down: "Move page down",
    delete_page_title: "Delete this page",
    click_page_to_place: "Click on a page to place",
    extract_modal_title: "Extract Pages",
    extract_range_label: "Page range (e.g. 1-3, 5):",
    extract_range_placeholder: "1-3, 5",
    extract_confirm_btn: "Extract to PDF",
    save_dialog_title: "Save PDF As",
    merge_dialog_title: "Select PDF to Merge",
    image_dialog_title: "Select Image or Signature (PNG/JPG)",
    saved_toast: "Saved PDF successfully",
    merged_toast: "Merged PDF successfully",
    extracted_toast: "Extracted pages successfully",
    unsaved_badge: "Edited",

    drop_pdf_title: "Drop PDF to Open",
    drop_pdf_hint: "Release to load the document",
    drop_pdf_only_error: "Only .pdf files are supported",
};

const TH: Translations = Translations {
    bookmarks_btn: "บุ๊กมาร์ก",
    marker_mode_on: "ปักหมุด: เปิด",
    marker_mode_off: "ปักหมุด",
    markers_btn: "หมุด",
    recent_files_btn: "ล่าสุด",
    open_pdf_btn: "เปิด PDF",
    file_dialog_title: "เลือกไฟล์ PDF",
    rotate_all_btn: "หมุนทุกหน้า",
    close_btn: "ปิด",
    language_title: "ภาษา",
    switch_to_dark: "เปลี่ยนเป็นโหมดมืด",
    switch_to_light: "เปลี่ยนเป็นโหมดสว่าง",
    zoom_out: "ย่อขนาด",
    zoom_in: "ขยายขนาด",
    zoom_reset: "รีเซ็ตขนาด",
    rotate_page_title: "หมุนหน้านี้ 90°",
    bookmark_page_title: "เพิ่ม/ลบบุ๊กมาร์กหน้านี้",

    pdf_load_failed: "โหลดไฟล์ PDF ไม่สำเร็จ",
    pdf_not_selected: "ยังไม่ได้เลือกไฟล์ PDF",
    welcome_title: "RustPDF",
    welcome_open_hint: "เปิดเอกสาร PDF เพื่อเริ่มอ่าน บันทึกบุ๊กมาร์ก และปักหมุดตำแหน่งสำคัญ",
    marker_delete_tooltip: "คลิกเพื่อลบหมุด",

    recent_files_empty: "ยังไม่มีประวัติไฟล์ล่าสุด\nเปิดไฟล์ PDF เพื่อเริ่มเก็บประวัติ",
    file_not_found: "ไม่พบไฟล์",

    bookmarks_empty: "ยังไม่มีบุ๊กมาร์ก\nเปิดไฟล์ PDF แล้วคลิกไอคอนบุ๊กมาร์กบนหน้าที่ต้องการ",

    markers_empty: "ยังไม่มีหมุดตำแหน่ง\nเปิดโหมดปักหมุดแล้วคลิกบนหน้า PDF เพื่อวางหมุด",
    marker_click_to_jump: "คลิกเพื่อไปยังหน้านี้",
    delete_btn: "ลบ",

    edit_btn: "แก้ไข",
    tool_text: "ข้อความ",
    tool_highlight: "ไฮไลต์",
    tool_image: "รูป/ลายเซ็น",
    text_input_placeholder: "พิมพ์ข้อความ (ไทย / EN)...",
    choose_image_btn: "เลือกรูปภาพ",
    merge_pdf_btn: "รวมไฟล์",
    extract_pages_btn: "แยกหน้า",
    save_btn: "บันทึก",
    save_as_btn: "บันทึกเป็น",
    reset_edits_btn: "ล้างการแก้",
    move_page_up: "เลื่อนหน้าขึ้น",
    move_page_down: "เลื่อนหน้าลง",
    delete_page_title: "ลบหน้านี้",
    click_page_to_place: "คลิกบนหน้า PDF เพื่อวาง",
    extract_modal_title: "แยกหน้า PDF",
    extract_range_label: "ช่วงหน้าที่ต้องการ (เช่น 1-3, 5):",
    extract_range_placeholder: "1-3, 5",
    extract_confirm_btn: "แยกเป็นไฟล์ PDF ใหม่",
    save_dialog_title: "บันทึกไฟล์ PDF เป็น",
    merge_dialog_title: "เลือกไฟล์ PDF ที่ต้องการนำมารวม",
    image_dialog_title: "เลือกรูปภาพหรือลายเซ็น (PNG/JPG)",
    saved_toast: "บันทึกไฟล์ PDF สำเร็จแล้ว",
    merged_toast: "รวมไฟล์ PDF สำเร็จแล้ว",
    extracted_toast: "แยกหน้า PDF สำเร็จแล้ว",
    unsaved_badge: "มีการแก้ไข",

    drop_pdf_title: "วางไฟล์ PDF เพื่อเปิด",
    drop_pdf_hint: "ปล่อยเมาส์เพื่อโหลดเอกสารทันที",
    drop_pdf_only_error: "รองรับเฉพาะไฟล์ .pdf เท่านั้น",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_language_is_english() {
        assert_eq!(Language::default(), Language::En);
        assert_eq!(Language::from_code("unknown"), Language::En);
        assert_eq!(Language::from_code("th"), Language::Th);
        assert_eq!(Language::En.as_code(), "en");
        assert_eq!(Language::Th.as_code(), "th");
    }

    #[test]
    fn translations_match_language() {
        assert_eq!(Language::En.t().open_pdf_btn, "Open PDF");
        assert_eq!(Language::Th.t().open_pdf_btn, "เปิด PDF");
        assert_eq!(Language::En.page_label(1), "Page 1");
        assert_eq!(Language::Th.page_label(1), "หน้า 1");
    }
}
