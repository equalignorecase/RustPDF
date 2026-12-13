#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use dioxus::html::HasFileData;
use dioxus::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;

// Module declarations
mod i18n;
mod types;
mod pdf;
mod storage;
mod ui;

// Import all types and functions from modules
use i18n::Language;
use types::*;
use pdf::*;
use storage::*;
use ui::components::popups::*;
use ui::icons::*;

fn main() -> Result<()> {
    let config = dioxus_desktop::Config::new()
        .with_window(
            dioxus_desktop::tao::window::WindowBuilder::new()
                .with_title("RustPDF")
                .with_inner_size(dioxus_desktop::tao::dpi::LogicalSize::new(1240.0, 840.0))
        );
    dioxus_desktop::launch::launch(app, vec![], config);

    Ok(())
}

fn app() -> Element {
    // Load persisted language and theme settings
    let initial_settings = load_settings();
    let mut language = use_signal(move || initial_settings.language);
    let mut theme = use_signal(move || initial_settings.theme);

    // Zoom percentage (50% - 200%, default 100%)
    let mut zoom_percent = use_signal(|| 100u32);

    // PDF file path state
    let mut pdf_path = use_signal(|| -> Option<PathBuf> {
        let args: Vec<String> = std::env::args().collect();
        if args.len() >= 2 {
            Some(PathBuf::from(&args[1]))
        } else {
            None
        }
    });

    // Reload counter to force re-reading PDF after saving/merging in place
    let mut reload_nonce = use_signal(|| 0u64);

    let mut page_cache = use_signal(|| HashMap::<usize, PdfPageData>::new());
    let mut is_loading = use_signal(|| false);
    let mut error_message = use_signal(|| String::new());
    let mut status_toast = use_signal(|| String::new());
    let mut loaded_key = use_signal(|| -> Option<(PathBuf, u64)> { None });

    // Recent files state
    let mut recent_files = use_signal(|| load_recent_files());
    let mut show_recent_files_popup = use_signal(|| false);

    // Page rotation & order state
    let mut page_rotations = use_signal(|| HashMap::<usize, RotationAngle>::new());
    let mut page_order = use_signal(|| Vec::<usize>::new());

    // Bookmark state
    let mut current_bookmark = use_signal(|| -> Option<ReadingBookmark> { None });
    let mut show_bookmarks_popup = use_signal(|| false);

    // Position marker state
    let mut position_markers = use_signal(|| Vec::<PositionMarker>::new());
    let mut show_markers_popup = use_signal(|| false);
    let mut marker_mode = use_signal(|| false);

    // PDF Edit Mode state
    let system_fonts = use_signal(|| list_system_ttf_fonts());
    let default_font = {
        let fonts = system_fonts();
        fonts
            .iter()
            .find(|f| f.name.eq_ignore_ascii_case("Sathu"))
            .or_else(|| fonts.iter().find(|f| f.name.eq_ignore_ascii_case("Ayuthaya")))
            .or_else(|| fonts.iter().find(|f| f.name.eq_ignore_ascii_case("Arial Unicode")))
            .or_else(|| fonts.first())
            .cloned()
    };
    let mut selected_font_name = use_signal(move || {
        default_font
            .as_ref()
            .map(|f| f.name.clone())
            .unwrap_or_else(|| "Helvetica".to_string())
    });
    let mut selected_font_path = use_signal(move || {
        system_fonts()
            .iter()
            .find(|f| f.name == selected_font_name())
            .map(|f| f.path.clone())
    });

    let mut edit_mode = use_signal(|| false);
    let mut active_tool = use_signal(|| EditTool::None);
    let mut editing_text_id = use_signal(|| -> Option<String> { None });
    let mut dragging = use_signal(|| -> Option<DragState> { None });
    let mut just_dragged = use_signal(|| false);
    let mut is_file_dragging = use_signal(|| false);
    let mut text_font_size = use_signal(|| 16.0f32);
    let mut text_color = use_signal(|| "#0F172A".to_string());
    let mut highlight_color = use_signal(|| "#FACC15".to_string());
    let mut highlight_width = use_signal(|| 0.28f32);
    let mut selected_image_path = use_signal(|| -> Option<String> { None });
    let mut selected_image_preview = use_signal(|| -> Option<String> { None });
    let mut image_width_ratio = use_signal(|| 0.25f32);

    // Pending annotations (burned into PDF on Save / Save As)
    let mut text_annotations = use_signal(|| Vec::<TextAnnotation>::new());
    let mut highlight_annotations = use_signal(|| Vec::<HighlightAnnotation>::new());
    let mut image_annotations = use_signal(|| Vec::<ImageAnnotation>::new());

    // Extract modal state
    let mut show_extract_modal = use_signal(|| false);
    let mut extract_range_input = use_signal(|| "1".to_string());

    // Memoized recent files
    let recent_files_list = use_memo(move || recent_files());

    // Fetch PDF metadata whenever path or reload_nonce changes
    let (total_pages, pdf_info) = use_memo(move || {
        let _nonce = reload_nonce();
        let t = language().t();
        if let Some(path) = pdf_path() {
            pdf::get_pdf_info(&path.to_string_lossy()).unwrap_or((0, t.pdf_load_failed.to_string()))
        } else {
            (0, t.pdf_not_selected.to_string())
        }
    })();

    // Load PDF pages whenever a new PDF is selected or reloaded
    use_effect(move || {
        let nonce = reload_nonce();
        if let Some(path) = pdf_path() {
            let key = (path.clone(), nonce);
            let should_load = loaded_key().as_ref() != Some(&key);

            if total_pages > 0 && !is_loading() && should_load {
                is_loading.set(true);
                page_cache.write().clear();
                error_message.set(String::new());
                page_order.set((0..total_pages).collect());
                text_annotations.write().clear();
                highlight_annotations.write().clear();
                image_annotations.write().clear();

                let rotations = load_page_rotations(&path.to_string_lossy());
                page_rotations.set(rotations.clone());

                let bookmark = load_reading_bookmark(&path.to_string_lossy());
                current_bookmark.set(bookmark);

                let markers = load_position_markers(&path.to_string_lossy());
                position_markers.set(markers);

                spawn(async move {
                    // Prioritize first 3 pages
                    for page_idx in 0..3.min(total_pages) {
                        let rotation = rotations.get(&page_idx).copied().unwrap_or(RotationAngle::None);
                        if let Ok(page_data) = render_pdf_page_with_text(&path.to_string_lossy(), page_idx, rotation) {
                            if page_data.page_index != page_idx {
                                continue;
                            }
                            page_cache.write().insert(page_idx, page_data);
                        }
                    }

                    // Render remaining pages in parallel batches
                    let chunk_size = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(8);
                    for chunk_start in (3..total_pages).step_by(chunk_size) {
                        let chunk_end = (chunk_start + chunk_size).min(total_pages);
                        let batch_futures: Vec<_> = (chunk_start..chunk_end)
                            .map(|page_idx| {
                                let path_clone = path.clone();
                                let rotation = rotations.get(&page_idx).copied().unwrap_or(RotationAngle::None);
                                Box::pin(async move {
                                    match render_pdf_page_with_text(&path_clone.to_string_lossy(), page_idx, rotation) {
                                        Ok(data) => Some((page_idx, data)),
                                        Err(_) => None,
                                    }
                                })
                            })
                            .collect();

                        let results = futures::future::join_all(batch_futures).await;
                        for result in results {
                            if let Some((page_idx, page_data)) = result {
                                if page_data.page_index != page_idx {
                                    continue;
                                }
                                page_cache.write().insert(page_idx, page_data);
                            }
                        }

                        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
                    }

                    is_loading.set(false);
                    loaded_key.set(Some(key));
                });
            }
        }
    });

    // Collect rendered pages in current edited `page_order`
    let rendered_pages = use_memo(move || {
        let mut pages = Vec::new();
        let order = page_order();
        let cache = page_cache();
        for (display_idx, &src_idx) in order.iter().enumerate() {
            if let Some(page_data) = cache.get(&src_idx) {
                pages.push((display_idx, src_idx, page_data.clone()));
            }
        }
        pages
    });

    let build_pending_edits = move || -> PendingEdits {
        PendingEdits {
            page_order: page_order(),
            rotations: page_rotations(),
            texts: text_annotations()
                .into_iter()
                .filter(|t| !t.text.trim().is_empty())
                .collect(),
            highlights: highlight_annotations(),
            images: image_annotations(),
        }
    };

    let lang = language();
    let t = lang.t();
    let current_theme = theme();
    let zoom = zoom_percent();
    let page_max_width = (800.0 * (zoom as f64 / 100.0)).round();
    let current_edits = build_pending_edits();
    let has_unsaved_edits = pdf_path().is_some() && current_edits.has_changes(total_pages);
    let visible_page_count = page_order().len().max(total_pages);

    let active_file_name = pdf_path()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "RustPDF".to_string());

    let open_pdf_action = move || {
        let dialog_title = language().t().file_dialog_title;
        spawn(async move {
            if let Some(file_handle) = rfd::AsyncFileDialog::new()
                .add_filter("PDF files", &["pdf"])
                .set_title(dialog_title)
                .pick_file()
                .await
            {
                let selected_path = file_handle.path().to_path_buf();
                let _ = add_recent_file(
                    selected_path.to_string_lossy().to_string(),
                    selected_path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                );
                recent_files.set(load_recent_files());
                pdf_path.set(Some(selected_path));
                page_cache.write().clear();
                loaded_key.set(None);
                is_loading.set(false);
                status_toast.set(String::new());
            }
        });
    };

    let mut save_to_path_action = move |target_path: PathBuf| {
        if let Some(src_path) = pdf_path() {
            let edits = build_pending_edits();
            let toast_ok = language().t().saved_toast.to_string();
            match save_edited_pdf(
                &src_path.to_string_lossy(),
                &target_path.to_string_lossy(),
                &edits,
            ) {
                Ok(_) => {
                    // Clear saved per-file rotation override since rotations are now burned into the PDF
                    let _ = save_page_rotations(&target_path.to_string_lossy(), HashMap::new());
                    let file_name = target_path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    let _ = add_recent_file(target_path.to_string_lossy().to_string(), file_name);
                    recent_files.set(load_recent_files());
                    pdf_path.set(Some(target_path));
                    reload_nonce.set(reload_nonce() + 1);
                    loaded_key.set(None);
                    error_message.set(String::new());
                    status_toast.set(toast_ok);
                }
                Err(e) => {
                    error_message.set(format!("Save failed: {}", e));
                }
            }
        }
    };

    // Bridge Signal<Option<PathBuf>> for existing popups
    let loaded_pdf_path_compat = use_signal(|| -> Option<PathBuf> { None });
    use_effect(move || {
        if loaded_pdf_path_compat().is_none() && pdf_path().is_some() {
            // Keep popup file switching working with loaded_key
            if let Some(p) = pdf_path() {
                if loaded_key().as_ref().map(|(kp, _)| kp) != Some(&p) {
                    loaded_key.set(None);
                }
            }
        }
    });

    rsx! {
        head {
            style { {include_str!("../assets/style.css")} }
        }
        div {
            class: "app",
            "data-theme": "{current_theme.as_str()}",
            prevent_default: "ondragover ondrop",
            ondragover: move |_| {
                if !is_file_dragging() {
                    is_file_dragging.set(true);
                }
            },
            ondragleave: move |_| {
                is_file_dragging.set(false);
            },
            ondrop: move |evt| {
                is_file_dragging.set(false);
                if let Some(file_engine) = evt.files() {
                    let files = file_engine.files();
                    if let Some(pdf_str) = files
                        .iter()
                        .find(|p| p.to_lowercase().ends_with(".pdf"))
                    {
                        let dropped_path = PathBuf::from(pdf_str);
                        if dropped_path.exists() {
                            let file_name = dropped_path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            let _ = add_recent_file(
                                dropped_path.to_string_lossy().to_string(),
                                file_name,
                            );
                            recent_files.set(load_recent_files());
                            pdf_path.set(Some(dropped_path));
                            page_cache.write().clear();
                            loaded_key.set(None);
                            is_loading.set(false);
                            editing_text_id.set(None);
                            error_message.set(String::new());
                            status_toast.set(String::new());
                        }
                    } else if !files.is_empty() {
                        error_message.set(language().t().drop_pdf_only_error.to_string());
                    }
                }
            },
            onmouseup: move |_| {
                if let Some(drag) = dragging() {
                    if drag.moved {
                        just_dragged.set(true);
                    }
                    dragging.set(None);
                }
            },

            // Single-row macOS Minimal Top Toolbar
            header { class: "toolbar",
                div { class: "toolbar-left",
                    div { class: "brand-mark",
                        IconFileText { size: 17 }
                    }
                    div { class: "doc-title-group",
                        span { class: "doc-title", title: "{active_file_name}", "{active_file_name}" }
                        if pdf_path().is_some() && total_pages > 0 {
                            span {
                                class: if is_loading() { "status-pill is-loading" } else { "status-pill" },
                                if is_loading() {
                                    "{lang.pages_loading(rendered_pages().len(), total_pages)}"
                                } else {
                                    "{lang.pages_loaded(visible_page_count)}"
                                }
                            }
                        }
                        if has_unsaved_edits {
                            span { class: "status-pill is-loading", "{t.unsaved_badge}" }
                        }
                    }
                }

                if pdf_path().is_some() && total_pages > 0 {
                    div { class: "toolbar-center",
                        div { class: "zoom-group",
                            button {
                                class: "btn btn-ghost btn-icon-sm",
                                title: "{t.zoom_out}",
                                disabled: zoom <= 50,
                                onclick: move |_| {
                                    let next = zoom_percent().saturating_sub(15).max(50);
                                    zoom_percent.set(next);
                                },
                                IconMinus { size: 14 }
                            }
                            button {
                                class: "zoom-label",
                                title: "{t.zoom_reset}",
                                onclick: move |_| zoom_percent.set(100),
                                "{zoom}%"
                            }
                            button {
                                class: "btn btn-ghost btn-icon-sm",
                                title: "{t.zoom_in}",
                                disabled: zoom >= 200,
                                onclick: move |_| {
                                    let next = (zoom_percent() + 15).min(200);
                                    zoom_percent.set(next);
                                },
                                IconPlus { size: 14 }
                            }
                        }
                    }
                }

                div { class: "toolbar-right",
                    if pdf_path().is_some() {
                        button {
                            class: if edit_mode() { "btn btn-ghost btn-tool-active" } else { "btn btn-ghost" },
                            title: "{t.edit_btn}",
                            onclick: move |_| {
                                let next = !edit_mode();
                                edit_mode.set(next);
                                if next {
                                    marker_mode.set(false);
                                } else {
                                    active_tool.set(EditTool::None);
                                    text_annotations.write().retain(|a| !a.text.trim().is_empty());
                                    editing_text_id.set(None);
                                }
                            },
                            IconEdit { size: 15 }
                            span { class: "btn-label-hide-sm", "{t.edit_btn}" }
                        }
                    }

                    button {
                        class: "btn btn-ghost",
                        title: "{t.bookmarks_btn}",
                        onclick: move |_| show_bookmarks_popup.set(true),
                        IconBookmark { size: 15 }
                        span { class: "btn-label-hide-sm", "{t.bookmarks_btn}" }
                    }

                    if pdf_path().is_some() {
                        button {
                            class: if marker_mode() { "btn btn-ghost is-active" } else { "btn btn-ghost" },
                            title: if marker_mode() { t.marker_mode_on } else { t.marker_mode_off },
                            onclick: move |_| {
                                let next = !marker_mode();
                                marker_mode.set(next);
                                if next {
                                    active_tool.set(EditTool::None);
                                }
                            },
                            IconMapPin { size: 15 }
                            span { class: "btn-label-hide-sm",
                                {if marker_mode() { t.marker_mode_on } else { t.marker_mode_off }}
                            }
                        }
                        button {
                            class: "btn btn-ghost",
                            title: "{t.markers_btn}",
                            onclick: move |_| show_markers_popup.set(true),
                            IconList { size: 15 }
                            span { class: "count-badge", "{position_markers().len()}" }
                        }
                    }

                    button {
                        class: "btn btn-ghost",
                        title: "{t.recent_files_btn}",
                        onclick: move |_| show_recent_files_popup.set(true),
                        IconClock { size: 15 }
                        span { class: "btn-label-hide-sm", "{t.recent_files_btn}" }
                    }

                    if pdf_path().is_some() {
                        button {
                            class: "btn btn-ghost btn-icon",
                            title: "{t.rotate_all_btn}",
                            onclick: move |_| {
                                if let Some(path) = pdf_path() {
                                    let mut new_rotations = HashMap::new();
                                    for page_idx in 0..total_pages {
                                        let current_rotation = page_rotations().get(&page_idx).copied().unwrap_or(RotationAngle::None);
                                        new_rotations.insert(page_idx, current_rotation.next());
                                    }
                                    page_rotations.set(new_rotations.clone());
                                    let _ = save_page_rotations(&path.to_string_lossy(), new_rotations);
                                    page_cache.write().clear();
                                    loaded_key.set(None);
                                }
                            },
                            IconRotateCw { size: 15 }
                        }
                        button {
                            class: "btn btn-danger-ghost btn-icon",
                            title: "{t.close_btn}",
                            onclick: move |_| {
                                pdf_path.set(None);
                                page_cache.write().clear();
                                page_order.write().clear();
                                text_annotations.write().clear();
                                highlight_annotations.write().clear();
                                image_annotations.write().clear();
                                loaded_key.set(None);
                                is_loading.set(false);
                                marker_mode.set(false);
                                edit_mode.set(false);
                                active_tool.set(EditTool::None);
                                error_message.set(String::new());
                                status_toast.set(String::new());
                            },
                            IconX { size: 16 }
                        }
                    }

                    div { class: "toolbar-divider" }

                    button {
                        class: "btn btn-primary",
                        onclick: move |_| open_pdf_action(),
                        IconFolderOpen { size: 15 }
                        "{t.open_pdf_btn}"
                    }

                    select {
                        class: "lang-select",
                        title: "{t.language_title}",
                        value: "{lang.as_code()}",
                        onchange: move |evt| {
                            let new_lang = Language::from_code(&evt.value());
                            language.set(new_lang);
                            let _ = save_settings(&AppSettings {
                                language: new_lang,
                                theme: theme(),
                            });
                        },
                        option { value: "en", "EN" }
                        option { value: "th", "ไทย" }
                    }

                    button {
                        class: "btn btn-ghost btn-icon",
                        title: if current_theme == Theme::Light { t.switch_to_dark } else { t.switch_to_light },
                        onclick: move |_| {
                            let next_theme = theme().toggle();
                            theme.set(next_theme);
                            let _ = save_settings(&AppSettings {
                                language: language(),
                                theme: next_theme,
                            });
                        },
                        if current_theme == Theme::Light {
                            IconMoon { size: 16 }
                        } else {
                            IconSun { size: 16 }
                        }
                    }
                }
            }

            // Secondary Edit Bar (visible only when Edit Mode is ON and a PDF is open)
            if edit_mode() && pdf_path().is_some() && total_pages > 0 {
                div { class: "edit-bar",
                    div { class: "edit-bar-group",
                        button {
                            class: if active_tool() == EditTool::Text { "btn btn-ghost btn-tool-active" } else { "btn btn-ghost" },
                            onclick: move |_| {
                                active_tool.set(if active_tool() == EditTool::Text { EditTool::None } else { EditTool::Text });
                            },
                            IconType { size: 15 }
                            "{t.tool_text}"
                        }
                        button {
                            class: if active_tool() == EditTool::Highlight { "btn btn-ghost btn-tool-active" } else { "btn btn-ghost" },
                            onclick: move |_| {
                                active_tool.set(if active_tool() == EditTool::Highlight { EditTool::None } else { EditTool::Highlight });
                            },
                            IconHighlighter { size: 15 }
                            "{t.tool_highlight}"
                        }
                        button {
                            class: if active_tool() == EditTool::Image { "btn btn-ghost btn-tool-active" } else { "btn btn-ghost" },
                            onclick: move |_| {
                                active_tool.set(if active_tool() == EditTool::Image { EditTool::None } else { EditTool::Image });
                            },
                            IconImage { size: 15 }
                            "{t.tool_image}"
                        }

                        // Contextual options for the active tool
                        if active_tool() == EditTool::Text {
                            div { class: "toolbar-divider" }
                            select {
                                class: "edit-select font-select",
                                value: "{selected_font_name()}",
                                onchange: move |evt| {
                                    let chosen_name = evt.value();
                                    let chosen_path = system_fonts()
                                        .iter()
                                        .find(|f| f.name == chosen_name)
                                        .map(|f| f.path.clone());
                                    selected_font_name.set(chosen_name.clone());
                                    selected_font_path.set(chosen_path.clone());
                                    if let Some(active_id) = editing_text_id() {
                                        if let Some(item) = text_annotations.write().iter_mut().find(|a| a.id == active_id) {
                                            item.font_name = chosen_name;
                                            item.font_path = chosen_path;
                                        }
                                    }
                                },
                                for f in system_fonts().iter() {
                                    option { key: "{f.path}", value: "{f.name}", "{f.name}" }
                                }
                            }
                            div { class: "font-size-stepper",
                                button {
                                    class: "btn btn-ghost btn-icon-sm",
                                    onclick: move |_| {
                                        let next = (text_font_size() - 2.0).clamp(6.0, 144.0);
                                        text_font_size.set(next);
                                        if let Some(active_id) = editing_text_id() {
                                            if let Some(item) = text_annotations.write().iter_mut().find(|a| a.id == active_id) {
                                                item.font_size = next;
                                            }
                                        }
                                    },
                                    IconMinus { size: 13 }
                                }
                                input {
                                    class: "font-size-input",
                                    r#type: "number",
                                    min: "6",
                                    max: "144",
                                    step: "1",
                                    value: "{text_font_size() as u32}",
                                    oninput: move |evt| {
                                        if let Ok(sz) = evt.value().parse::<f32>() {
                                            let clamped = sz.clamp(6.0, 144.0);
                                            text_font_size.set(clamped);
                                            if let Some(active_id) = editing_text_id() {
                                                if let Some(item) = text_annotations.write().iter_mut().find(|a| a.id == active_id) {
                                                    item.font_size = clamped;
                                                }
                                            }
                                        }
                                    }
                                }
                                span { class: "font-size-unit", "pt" }
                                button {
                                    class: "btn btn-ghost btn-icon-sm",
                                    onclick: move |_| {
                                        let next = (text_font_size() + 2.0).clamp(6.0, 144.0);
                                        text_font_size.set(next);
                                        if let Some(active_id) = editing_text_id() {
                                            if let Some(item) = text_annotations.write().iter_mut().find(|a| a.id == active_id) {
                                                item.font_size = next;
                                            }
                                        }
                                    },
                                    IconPlus { size: 13 }
                                }
                            }
                            div { class: "swatch-group",
                                for hex in ["#0F172A", "#DC2626", "#2563EB", "#16A34A"] {
                                    button {
                                        key: "{hex}",
                                        class: if text_color() == hex { "color-swatch is-selected" } else { "color-swatch" },
                                        style: "background-color: {hex};",
                                        onclick: move |_| {
                                            text_color.set(hex.to_string());
                                            if let Some(active_id) = editing_text_id() {
                                                if let Some(item) = text_annotations.write().iter_mut().find(|a| a.id == active_id) {
                                                    item.color_hex = hex.to_string();
                                                }
                                            }
                                        },
                                    }
                                }
                            }
                            span { class: "edit-hint", "{t.click_page_to_place}" }
                        }

                        if active_tool() == EditTool::Highlight {
                            div { class: "toolbar-divider" }
                            div { class: "swatch-group",
                                for hex in ["#FACC15", "#4ADE80", "#60A5FA", "#F472B6"] {
                                    button {
                                        key: "{hex}",
                                        class: if highlight_color() == hex { "color-swatch is-selected" } else { "color-swatch" },
                                        style: "background-color: {hex};",
                                        onclick: move |_| highlight_color.set(hex.to_string()),
                                    }
                                }
                            }
                            select {
                                class: "edit-select",
                                value: "{(highlight_width() * 100.0) as u32}",
                                onchange: move |evt| {
                                    if let Ok(pct) = evt.value().parse::<f32>() {
                                        highlight_width.set(pct / 100.0);
                                    }
                                },
                                option { value: "15", "15%" }
                                option { value: "28", "28%" }
                                option { value: "45", "45%" }
                                option { value: "70", "70%" }
                            }
                            span { class: "edit-hint", "{t.click_page_to_place}" }
                        }

                        if active_tool() == EditTool::Image {
                            div { class: "toolbar-divider" }
                            button {
                                class: "btn btn-subtle",
                                onclick: move |_| {
                                    let dialog_title = language().t().image_dialog_title;
                                    spawn(async move {
                                        if let Some(handle) = rfd::AsyncFileDialog::new()
                                            .add_filter("Images", &["png", "jpg", "jpeg"])
                                            .set_title(dialog_title)
                                            .pick_file()
                                            .await
                                        {
                                            let path_str = handle.path().to_string_lossy().to_string();
                                            match load_image_preview_data_url(&path_str) {
                                                Ok(preview) => {
                                                    selected_image_path.set(Some(path_str));
                                                    selected_image_preview.set(Some(preview));
                                                    error_message.set(String::new());
                                                }
                                                Err(e) => error_message.set(format!("Image load failed: {}", e)),
                                            }
                                        }
                                    });
                                },
                                IconImage { size: 14 }
                                "{t.choose_image_btn}"
                            }
                            select {
                                class: "edit-select",
                                value: "{(image_width_ratio() * 100.0) as u32}",
                                onchange: move |evt| {
                                    if let Ok(pct) = evt.value().parse::<f32>() {
                                        image_width_ratio.set(pct / 100.0);
                                    }
                                },
                                option { value: "15", "15%" }
                                option { value: "25", "25%" }
                                option { value: "40", "40%" }
                                option { value: "60", "60%" }
                            }
                            if selected_image_path().is_some() {
                                span { class: "edit-hint", "{t.click_page_to_place}" }
                            }
                        }
                    }

                    div { class: "edit-bar-group",
                        button {
                            class: "btn btn-ghost",
                            onclick: move |_| {
                                let merge_title = language().t().merge_dialog_title;
                                let save_title = language().t().save_dialog_title;
                                let merged_ok = language().t().merged_toast.to_string();
                                let edits = build_pending_edits();
                                let src = pdf_path();
                                spawn(async move {
                                    if let Some(src_path) = src {
                                        if let Some(append_handle) = rfd::AsyncFileDialog::new()
                                            .add_filter("PDF files", &["pdf"])
                                            .set_title(merge_title)
                                            .pick_file()
                                            .await
                                        {
                                            if let Some(out_handle) = rfd::AsyncFileDialog::new()
                                                .add_filter("PDF files", &["pdf"])
                                                .set_file_name("merged.pdf")
                                                .set_title(save_title)
                                                .save_file()
                                                .await
                                            {
                                                let out_path = out_handle.path().to_path_buf();
                                                match merge_pdf_files(
                                                    &src_path.to_string_lossy(),
                                                    &append_handle.path().to_string_lossy(),
                                                    &out_path.to_string_lossy(),
                                                    &edits,
                                                ) {
                                                    Ok(_) => {
                                                        pdf_path.set(Some(out_path));
                                                        reload_nonce.set(reload_nonce() + 1);
                                                        loaded_key.set(None);
                                                        error_message.set(String::new());
                                                        status_toast.set(merged_ok);
                                                    }
                                                    Err(e) => error_message.set(format!("Merge failed: {}", e)),
                                                }
                                            }
                                        }
                                    }
                                });
                            },
                            IconFilePlus { size: 15 }
                            "{t.merge_pdf_btn}"
                        }
                        button {
                            class: "btn btn-ghost",
                            onclick: move |_| {
                                extract_range_input.set(format!("1-{}", visible_page_count));
                                show_extract_modal.set(true);
                            },
                            IconScissors { size: 15 }
                            "{t.extract_pages_btn}"
                        }

                        div { class: "toolbar-divider" }

                        button {
                            class: "btn btn-ghost",
                            disabled: !has_unsaved_edits,
                            onclick: move |_| {
                                page_order.set((0..total_pages).collect());
                                text_annotations.write().clear();
                                highlight_annotations.write().clear();
                                image_annotations.write().clear();
                                editing_text_id.set(None);
                                status_toast.set(String::new());
                            },
                            IconUndo { size: 15 }
                            "{t.reset_edits_btn}"
                        }
                        button {
                            class: "btn btn-subtle",
                            disabled: !has_unsaved_edits,
                            onclick: move |_| {
                                if let Some(path) = pdf_path() {
                                    save_to_path_action(path);
                                }
                            },
                            IconSave { size: 15 }
                            "{t.save_btn}"
                        }
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| {
                                let save_title = language().t().save_dialog_title;
                                let default_name = pdf_path()
                                    .and_then(|p| p.file_stem().map(|s| format!("{}_edited.pdf", s.to_string_lossy())))
                                    .unwrap_or_else(|| "edited.pdf".to_string());
                                spawn(async move {
                                    if let Some(handle) = rfd::AsyncFileDialog::new()
                                        .add_filter("PDF files", &["pdf"])
                                        .set_file_name(&default_name)
                                        .set_title(save_title)
                                        .save_file()
                                        .await
                                    {
                                        save_to_path_action(handle.path().to_path_buf());
                                    }
                                });
                            },
                            IconSave { size: 15 }
                            "{t.save_as_btn}"
                        }
                    }
                }
            }

            if !error_message().is_empty() {
                div { class: "error-banner", "{error_message()}" }
            }

            if !status_toast().is_empty() {
                div { class: "toast-banner",
                    span { "{status_toast()}" }
                    button {
                        class: "btn btn-ghost btn-icon-sm",
                        onclick: move |_| status_toast.set(String::new()),
                        IconX { size: 14 }
                    }
                }
            }

            main { class: "workspace",
                if pdf_path().is_none() {
                    div { class: "welcome-container",
                        div { class: "welcome-card",
                            div { class: "welcome-icon",
                                IconFileText { size: 26 }
                            }
                            h2 { "{t.welcome_title}" }
                            p { "{t.welcome_open_hint}" }
                            div { class: "welcome-actions",
                                button {
                                    class: "btn btn-primary",
                                    onclick: move |_| open_pdf_action(),
                                    IconFolderOpen { size: 16 }
                                    "{t.open_pdf_btn}"
                                }
                                if !recent_files_list().is_empty() {
                                    button {
                                        class: "btn btn-subtle",
                                        onclick: move |_| show_recent_files_popup.set(true),
                                        IconClock { size: 16 }
                                        "{t.recent_files_btn}"
                                    }
                                }
                            }
                        }
                    }
                } else if total_pages == 0 {
                    div { class: "error-banner", "{pdf_info}" }
                } else {
                    div { class: "pdf-viewer",
                        for (display_idx, src_idx, page_data) in rendered_pages.read().iter() {
                            div {
                                key: "{display_idx}-{src_idx}",
                                class: "page-container",
                                div { class: "page-header",
                                    span { class: "page-number", "{lang.page_label(display_idx + 1)}" }

                                    if edit_mode() {
                                        button {
                                            class: "page-action-btn",
                                            title: "{t.move_page_up}",
                                            disabled: *display_idx == 0,
                                            onclick: {
                                                let d_idx = *display_idx;
                                                move |_| {
                                                    if d_idx > 0 {
                                                        page_order.write().swap(d_idx, d_idx - 1);
                                                    }
                                                }
                                            },
                                            IconArrowUp { size: 14 }
                                        }
                                        button {
                                            class: "page-action-btn",
                                            title: "{t.move_page_down}",
                                            disabled: *display_idx + 1 >= page_order().len(),
                                            onclick: {
                                                let d_idx = *display_idx;
                                                move |_| {
                                                    let len = page_order().len();
                                                    if d_idx + 1 < len {
                                                        page_order.write().swap(d_idx, d_idx + 1);
                                                    }
                                                }
                                            },
                                            IconArrowDown { size: 14 }
                                        }
                                        button {
                                            class: "page-action-btn",
                                            title: "{t.delete_page_title}",
                                            disabled: page_order().len() <= 1,
                                            onclick: {
                                                let d_idx = *display_idx;
                                                let s_idx = *src_idx;
                                                move |_| {
                                                    if page_order().len() > 1 {
                                                        page_order.write().remove(d_idx);
                                                        text_annotations.write().retain(|a| a.page_index != s_idx);
                                                        highlight_annotations.write().retain(|a| a.page_index != s_idx);
                                                        image_annotations.write().retain(|a| a.page_index != s_idx);
                                                    }
                                                }
                                            },
                                            IconTrash { size: 14 }
                                        }
                                    }

                                    button {
                                        class: "page-action-btn",
                                        title: "{t.rotate_page_title}",
                                        onclick: {
                                            let s_idx = *src_idx;
                                            move |_| {
                                                if let Some(path) = pdf_path() {
                                                    let current_rotation = page_rotations().get(&s_idx).copied().unwrap_or(RotationAngle::None);
                                                    let new_rotation = current_rotation.next();
                                                    page_rotations.write().insert(s_idx, new_rotation);
                                                    let _ = save_page_rotations(&path.to_string_lossy(), page_rotations());

                                                    let path_clone = path.clone();
                                                    spawn(async move {
                                                        if let Ok(page_data) = render_pdf_page_with_text(&path_clone.to_string_lossy(), s_idx, new_rotation) {
                                                            page_cache.write().insert(s_idx, page_data);
                                                        }
                                                    });
                                                }
                                            }
                                        },
                                        IconRotateCw { size: 14 }
                                    }
                                    button {
                                        class: if current_bookmark().map_or(false, |b| b.current_page == *src_idx) {
                                            "page-action-btn is-bookmarked"
                                        } else {
                                            "page-action-btn"
                                        },
                                        title: "{t.bookmark_page_title}",
                                        onclick: {
                                            let s_idx = *src_idx;
                                            move |_| {
                                                if let Some(path) = pdf_path() {
                                                    let path_str = path.to_string_lossy().to_string();
                                                    let is_currently_bookmarked = current_bookmark()
                                                        .map_or(false, |b| b.current_page == s_idx);

                                                    if is_currently_bookmarked {
                                                        let _ = delete_reading_bookmark(&path_str);
                                                        current_bookmark.set(None);
                                                    } else {
                                                        let bookmark = ReadingBookmark {
                                                            pdf_path: path_str.clone(),
                                                            current_page: s_idx,
                                                            total_pages,
                                                            last_read_time: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),
                                                            reading_progress: (s_idx + 1) as f32 / total_pages as f32,
                                                        };
                                                        let _ = save_reading_bookmark(bookmark.clone());
                                                        current_bookmark.set(Some(bookmark));
                                                    }

                                                    let markers = load_position_markers(&path_str);
                                                    position_markers.set(markers);
                                                }
                                            }
                                        },
                                        IconBookmark {
                                            size: 14,
                                            filled: current_bookmark().map_or(false, |b| b.current_page == *src_idx),
                                        }
                                    }
                                }

                                div {
                                    class: "page-wrapper",
                                    id: "page-wrapper-{src_idx}",
                                    style: format!(
                                        "max-width: {}px; cursor: {};",
                                        page_max_width,
                                        if dragging().is_some() {
                                            "grabbing"
                                        } else if marker_mode() || (edit_mode() && active_tool() != EditTool::None) {
                                            "crosshair"
                                        } else {
                                            "default"
                                        }
                                    ),
                                    onmousemove: {
                                        let s_idx = *src_idx;
                                        move |evt| {
                                            if let Some(mut drag) = dragging() {
                                                if drag.page_index != s_idx {
                                                    return;
                                                }
                                                let client = evt.data().client_coordinates();
                                                let dx_px = client.x - drag.start_client_x;
                                                let dy_px = client.y - drag.start_client_y;
                                                if dx_px.abs() >= 4.0 || dy_px.abs() >= 4.0 {
                                                    drag.moved = true;
                                                }
                                                if drag.moved {
                                                    let (actual_width, actual_height) = if let Some(pd) = page_cache().get(&s_idx) {
                                                        (pd.page_width, pd.page_height)
                                                    } else {
                                                        (1000.0, 1294.0)
                                                    };
                                                    let display_width = 800.0 * (zoom_percent() as f64 / 100.0);
                                                    let display_height = display_width * (actual_height as f64 / actual_width as f64);
                                                    let new_x = (drag.orig_x + (dx_px / display_width) as f32).clamp(0.0, 0.98);
                                                    let new_y = (drag.orig_y + (dy_px / display_height) as f32).clamp(0.0, 0.98);
                                                    match drag.kind {
                                                        DragKind::Text => {
                                                            if let Some(item) = text_annotations.write().iter_mut().find(|a| a.id == drag.id) {
                                                                item.x = new_x;
                                                                item.y = new_y;
                                                            }
                                                        }
                                                        DragKind::Highlight => {
                                                            if let Some(item) = highlight_annotations.write().iter_mut().find(|a| a.id == drag.id) {
                                                                item.x = new_x;
                                                                item.y = new_y;
                                                            }
                                                        }
                                                        DragKind::Image => {
                                                            if let Some(item) = image_annotations.write().iter_mut().find(|a| a.id == drag.id) {
                                                                item.x = new_x;
                                                                item.y = new_y;
                                                            }
                                                        }
                                                    }
                                                }
                                                dragging.set(Some(drag));
                                            }
                                        }
                                    },
                                    onclick: {
                                        let s_idx = *src_idx;
                                        move |evt| {
                                            if just_dragged() {
                                                just_dragged.set(false);
                                                return;
                                            }
                                            let coords = evt.data().element_coordinates();
                                            let (actual_width, actual_height) = if let Some(pd) = page_cache().get(&s_idx) {
                                                (pd.page_width, pd.page_height)
                                            } else {
                                                (1000.0, 1294.0)
                                            };

                                            let display_width = 800.0 * (zoom_percent() as f64 / 100.0);
                                            let display_height = display_width * (actual_height as f64 / actual_width as f64);
                                            let x = (coords.x / display_width).clamp(0.0, 1.0) as f32;
                                            let y = (coords.y / display_height).clamp(0.0, 1.0) as f32;

                                            // Edit tool placement takes priority when in Edit Mode
                                            if edit_mode() && active_tool() != EditTool::None {
                                                match active_tool() {
                                                    EditTool::Text => {
                                                        // If currently editing a box, clicking outside commits it (and drops if empty)
                                                        if let Some(active_id) = editing_text_id() {
                                                            text_annotations.write().retain(|a| a.id != active_id || !a.text.trim().is_empty());
                                                            editing_text_id.set(None);
                                                            return;
                                                        }
                                                        let new_id = uuid::Uuid::new_v4().to_string();
                                                        text_annotations.write().push(TextAnnotation {
                                                            id: new_id.clone(),
                                                            page_index: s_idx,
                                                            x,
                                                            y,
                                                            text: String::new(),
                                                            font_size: text_font_size(),
                                                            color_hex: text_color(),
                                                            font_name: selected_font_name(),
                                                            font_path: selected_font_path(),
                                                        });
                                                        editing_text_id.set(Some(new_id.clone()));
                                                        eval(&format!(
                                                            "setTimeout(() => {{ const el = document.getElementById('inline-text-{}'); if (el) el.focus(); }}, 20);",
                                                            new_id
                                                        ));
                                                    }
                                                    EditTool::Highlight => {
                                                        highlight_annotations.write().push(HighlightAnnotation {
                                                            id: uuid::Uuid::new_v4().to_string(),
                                                            page_index: s_idx,
                                                            x,
                                                            y,
                                                            width: highlight_width(),
                                                            height: 0.028,
                                                            color_hex: highlight_color(),
                                                        });
                                                    }
                                                    EditTool::Image => {
                                                        if let (Some(img_path), Some(preview)) = (selected_image_path(), selected_image_preview()) {
                                                            image_annotations.write().push(ImageAnnotation {
                                                                id: uuid::Uuid::new_v4().to_string(),
                                                                page_index: s_idx,
                                                                x,
                                                                y,
                                                                width: image_width_ratio(),
                                                                image_path: img_path,
                                                                preview_data_url: preview,
                                                            });
                                                        }
                                                    }
                                                    EditTool::None => {}
                                                }
                                                return;
                                            }

                                            if marker_mode() {
                                                if let Some(path) = pdf_path() {
                                                    let marker = PositionMarker::new(s_idx, x, y, String::new());
                                                    let _ = save_position_marker(&path.to_string_lossy(), marker);
                                                    let markers = load_position_markers(&path.to_string_lossy());
                                                    position_markers.set(markers);
                                                }
                                            }
                                        }
                                    },
                                    img {
                                        src: "{page_data.image_data}",
                                        alt: "PDF Page {display_idx + 1}",
                                        class: "pdf-page",
                                    }
                                    div {
                                        class: "text-overlay",
                                        id: "text-overlay-{src_idx}",
                                        for (text_idx, text_elem) in page_data.text_elements.iter().enumerate() {
                                            span {
                                                key: "p{src_idx}t{text_idx}",
                                                class: "selectable-text",
                                                style: "left: {text_elem.bounds.x / page_data.page_width * 100.0}%; top: {text_elem.bounds.y / page_data.page_height * 100.0}%; width: {text_elem.bounds.width / page_data.page_width * 100.0}%; height: {text_elem.bounds.height / page_data.page_height * 100.0}%; font-size: {(text_elem.font_size / page_data.page_height * 100.0).max(0.8)}%;",
                                                "{text_elem.text} "
                                            }
                                        }
                                    }
                                    div { class: "marker-overlay",
                                        for marker in position_markers().iter().filter(|m| m.page_index == *src_idx) {
                                            div {
                                                key: "marker-{marker.id}",
                                                class: "position-marker",
                                                style: "left: {marker.x * 100.0}%; top: {marker.y * 100.0}%;",
                                                onclick: {
                                                    let marker_id = marker.id.clone();
                                                    move |evt| {
                                                        evt.stop_propagation();
                                                        if let Some(path) = pdf_path() {
                                                            let _ = delete_position_marker(&path.to_string_lossy(), &marker_id);
                                                            let markers = load_position_markers(&path.to_string_lossy());
                                                            position_markers.set(markers);
                                                        }
                                                    }
                                                },
                                                title: "{t.marker_delete_tooltip}"
                                            }
                                        }
                                    }

                                    // Live Edit Overlays (Highlights, Images, Text Boxes)
                                    div { class: "edit-overlay-layer",
                                        for hl in highlight_annotations().iter().filter(|h| h.page_index == *src_idx) {
                                            div {
                                                key: "hl-{hl.id}",
                                                class: "overlay-highlight",
                                                style: "left: {hl.x * 100.0}%; top: {hl.y * 100.0}%; width: {hl.width * 100.0}%; height: {hl.height * 100.0}%; background-color: {hl.color_hex};",
                                                onmousedown: {
                                                    let id = hl.id.clone();
                                                    let s_idx = *src_idx;
                                                    let orig_x = hl.x;
                                                    let orig_y = hl.y;
                                                    move |evt| {
                                                        evt.stop_propagation();
                                                        let client = evt.data().client_coordinates();
                                                        dragging.set(Some(DragState {
                                                            kind: DragKind::Highlight,
                                                            id: id.clone(),
                                                            page_index: s_idx,
                                                            start_client_x: client.x,
                                                            start_client_y: client.y,
                                                            orig_x,
                                                            orig_y,
                                                            moved: false,
                                                        }));
                                                    }
                                                },
                                                onclick: move |evt| {
                                                    evt.stop_propagation();
                                                    just_dragged.set(false);
                                                },
                                                button {
                                                    class: "overlay-delete-btn",
                                                    title: "{t.delete_btn}",
                                                    onmousedown: move |evt| evt.stop_propagation(),
                                                    onclick: {
                                                        let id = hl.id.clone();
                                                        move |evt| {
                                                            evt.stop_propagation();
                                                            highlight_annotations.write().retain(|h| h.id != id);
                                                        }
                                                    },
                                                    "×"
                                                }
                                            }
                                        }
                                        for im in image_annotations().iter().filter(|i| i.page_index == *src_idx) {
                                            div {
                                                key: "im-{im.id}",
                                                class: "overlay-image",
                                                style: "left: {im.x * 100.0}%; top: {im.y * 100.0}%; width: {im.width * 100.0}%;",
                                                onmousedown: {
                                                    let id = im.id.clone();
                                                    let s_idx = *src_idx;
                                                    let orig_x = im.x;
                                                    let orig_y = im.y;
                                                    move |evt| {
                                                        evt.stop_propagation();
                                                        let client = evt.data().client_coordinates();
                                                        dragging.set(Some(DragState {
                                                            kind: DragKind::Image,
                                                            id: id.clone(),
                                                            page_index: s_idx,
                                                            start_client_x: client.x,
                                                            start_client_y: client.y,
                                                            orig_x,
                                                            orig_y,
                                                            moved: false,
                                                        }));
                                                    }
                                                },
                                                onclick: move |evt| {
                                                    evt.stop_propagation();
                                                    just_dragged.set(false);
                                                },
                                                img { src: "{im.preview_data_url}", alt: "Inserted image" }
                                                button {
                                                    class: "overlay-delete-btn",
                                                    title: "{t.delete_btn}",
                                                    onmousedown: move |evt| evt.stop_propagation(),
                                                    onclick: {
                                                        let id = im.id.clone();
                                                        move |evt| {
                                                            evt.stop_propagation();
                                                            image_annotations.write().retain(|i| i.id != id);
                                                        }
                                                    },
                                                    "×"
                                                }
                                            }
                                        }
                                        for txt in text_annotations().iter().filter(|t| t.page_index == *src_idx) {
                                            if editing_text_id().as_deref() == Some(txt.id.as_str()) {
                                                div {
                                                    key: "tx-edit-{txt.id}",
                                                    class: "overlay-text-editor",
                                                    style: "left: {txt.x * 100.0}%; top: {txt.y * 100.0}%;",
                                                    onclick: move |evt| evt.stop_propagation(),
                                                    textarea {
                                                        id: "inline-text-{txt.id}",
                                                        class: "inline-text-input",
                                                        rows: "{txt.text.lines().count().max(1)}",
                                                        placeholder: "{t.text_input_placeholder}",
                                                        style: "font-size: {txt.font_size * (zoom as f32 / 100.0)}px; color: {txt.color_hex}; font-family: '{txt.font_name}', -apple-system, sans-serif;",
                                                        value: "{txt.text}",
                                                        oninput: {
                                                            let id = txt.id.clone();
                                                            move |evt| {
                                                                let val = evt.value();
                                                                if let Some(item) = text_annotations.write().iter_mut().find(|a| a.id == id) {
                                                                    item.text = val;
                                                                }
                                                            }
                                                        },
                                                        onkeydown: {
                                                            let id = txt.id.clone();
                                                            move |evt| {
                                                                if evt.key() == Key::Escape {
                                                                    text_annotations.write().retain(|a| a.id != id || !a.text.trim().is_empty());
                                                                    editing_text_id.set(None);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    button {
                                                        class: "overlay-delete-btn",
                                                        title: "{t.delete_btn}",
                                                        onmousedown: move |evt| evt.stop_propagation(),
                                                        onclick: {
                                                            let id = txt.id.clone();
                                                            move |evt| {
                                                                evt.stop_propagation();
                                                                text_annotations.write().retain(|a| a.id != id);
                                                                editing_text_id.set(None);
                                                            }
                                                        },
                                                        "×"
                                                    }
                                                }
                                            } else {
                                                div {
                                                    key: "tx-{txt.id}",
                                                    class: "overlay-text-box",
                                                    style: "left: {txt.x * 100.0}%; top: {txt.y * 100.0}%; font-size: {txt.font_size * (zoom as f32 / 100.0)}px; color: {txt.color_hex}; font-family: '{txt.font_name}', -apple-system, sans-serif;",
                                                    onmousedown: {
                                                        let id = txt.id.clone();
                                                        let s_idx = *src_idx;
                                                        let orig_x = txt.x;
                                                        let orig_y = txt.y;
                                                        move |evt| {
                                                            evt.stop_propagation();
                                                            let client = evt.data().client_coordinates();
                                                            dragging.set(Some(DragState {
                                                                kind: DragKind::Text,
                                                                id: id.clone(),
                                                                page_index: s_idx,
                                                                start_client_x: client.x,
                                                                start_client_y: client.y,
                                                                orig_x,
                                                                orig_y,
                                                                moved: false,
                                                            }));
                                                        }
                                                    },
                                                    onclick: {
                                                        let id = txt.id.clone();
                                                        let sz = txt.font_size;
                                                        let col = txt.color_hex.clone();
                                                        let fname = txt.font_name.clone();
                                                        let fpath = txt.font_path.clone();
                                                        move |evt| {
                                                            evt.stop_propagation();
                                                            if just_dragged() {
                                                                just_dragged.set(false);
                                                                return;
                                                            }
                                                            if edit_mode() {
                                                                active_tool.set(EditTool::Text);
                                                                text_font_size.set(sz);
                                                                text_color.set(col.clone());
                                                                selected_font_name.set(fname.clone());
                                                                selected_font_path.set(fpath.clone());
                                                                editing_text_id.set(Some(id.clone()));
                                                                eval(&format!(
                                                                    "setTimeout(() => {{ const el = document.getElementById('inline-text-{}'); if (el) el.focus(); }}, 20);",
                                                                    id
                                                                ));
                                                            }
                                                        }
                                                    },
                                                    "{txt.text}"
                                                    button {
                                                        class: "overlay-delete-btn",
                                                        title: "{t.delete_btn}",
                                                        onmousedown: move |evt| evt.stop_propagation(),
                                                        onclick: {
                                                            let id = txt.id.clone();
                                                            move |evt| {
                                                                evt.stop_propagation();
                                                                text_annotations.write().retain(|a| a.id != id);
                                                            }
                                                        },
                                                        "×"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if is_loading() && rendered_pages.read().len() < total_pages {
                            div { class: "loading-pages-placeholder",
                                "{lang.remaining_pages(total_pages - rendered_pages.read().len())}"
                            }
                        }
                    }
                }
            }

            // File Drag & Drop Overlay
            if is_file_dragging() {
                div { class: "drop-overlay",
                    div { class: "drop-card",
                        div { class: "drop-card-icon",
                            IconFileText { size: 24 }
                        }
                        h3 { "{t.drop_pdf_title}" }
                        p { "{t.drop_pdf_hint}" }
                    }
                }
            }

            // Extract Pages Modal
            if show_extract_modal() {
                div {
                    class: "modal-overlay",
                    onclick: move |_| show_extract_modal.set(false),
                    div {
                        class: "modal-card",
                        onclick: move |e| e.stop_propagation(),
                        div { class: "modal-header",
                            h2 { class: "modal-title",
                                IconScissors { size: 17 }
                                "{t.extract_modal_title}"
                            }
                            button {
                                class: "btn btn-ghost btn-icon",
                                title: "{t.close_btn}",
                                onclick: move |_| show_extract_modal.set(false),
                                IconX { size: 16 }
                            }
                        }
                        div { class: "modal-body",
                            div { class: "modal-field",
                                label { "{t.extract_range_label}" }
                                input {
                                    r#type: "text",
                                    placeholder: "{t.extract_range_placeholder}",
                                    value: "{extract_range_input()}",
                                    oninput: move |evt| extract_range_input.set(evt.value()),
                                }
                            }
                            div { class: "modal-footer",
                                button {
                                    class: "btn btn-ghost",
                                    onclick: move |_| show_extract_modal.set(false),
                                    "{t.close_btn}"
                                }
                                button {
                                    class: "btn btn-primary",
                                    onclick: move |_| {
                                        let range_str = extract_range_input();
                                        let save_title = language().t().save_dialog_title;
                                        let ok_msg = language().t().extracted_toast.to_string();
                                        let src = pdf_path();
                                        show_extract_modal.set(false);
                                        spawn(async move {
                                            if let Some(src_path) = src {
                                                if let Some(out_handle) = rfd::AsyncFileDialog::new()
                                                    .add_filter("PDF files", &["pdf"])
                                                    .set_file_name("extracted.pdf")
                                                    .set_title(save_title)
                                                    .save_file()
                                                    .await
                                                {
                                                    match extract_pdf_pages(
                                                        &src_path.to_string_lossy(),
                                                        &range_str,
                                                        &out_handle.path().to_string_lossy(),
                                                    ) {
                                                        Ok(_) => {
                                                            error_message.set(String::new());
                                                            status_toast.set(ok_msg);
                                                        }
                                                        Err(e) => error_message.set(format!("Extract failed: {}", e)),
                                                    }
                                                }
                                            }
                                        });
                                    },
                                    "{t.extract_confirm_btn}"
                                }
                            }
                        }
                    }
                }
            }

            // Modals inside .app so they inherit [data-theme] tokens
            if show_bookmarks_popup() {
                bookmarks_popup {
                    show_bookmarks_popup: show_bookmarks_popup,
                    pdf_path: pdf_path,
                    page_cache: page_cache,
                    loaded_pdf_path: loaded_pdf_path_compat,
                    is_loading: is_loading,
                    recent_files: recent_files,
                    current_bookmark: current_bookmark,
                    language: language,
                }
            }

            if show_markers_popup() {
                markers_popup {
                    show_markers_popup: show_markers_popup,
                    position_markers: position_markers,
                    pdf_path: pdf_path,
                    language: language,
                }
            }

            if show_recent_files_popup() {
                recent_files_popup {
                    show_recent_files_popup: show_recent_files_popup,
                    recent_files_list: recent_files_list,
                    recent_files: recent_files,
                    pdf_path: pdf_path,
                    page_cache: page_cache,
                    loaded_pdf_path: loaded_pdf_path_compat,
                    is_loading: is_loading,
                    language: language,
                }
            }
        }
    }
}
