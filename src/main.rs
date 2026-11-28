use anyhow::Result;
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
    // Allow optional CLI file argument so users can also pick files inside the app
    let config = dioxus_desktop::Config::new()
        .with_window(
            dioxus_desktop::tao::window::WindowBuilder::new()
                .with_title("RustPDF")
                .with_inner_size(dioxus_desktop::tao::dpi::LogicalSize::new(1200.0, 820.0))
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

    // PDF file path state (defaults to None unless passed via CLI)
    let mut pdf_path = use_signal(|| -> Option<PathBuf> {
        let args: Vec<String> = std::env::args().collect();
        if args.len() >= 2 {
            Some(PathBuf::from(&args[1]))
        } else {
            None
        }
    });

    let mut page_cache = use_signal(|| HashMap::<usize, PdfPageData>::new());
    let mut is_loading = use_signal(|| false);
    let mut error_message = use_signal(|| String::new());
    let mut loaded_pdf_path = use_signal(|| -> Option<PathBuf> { None });

    // Recent files state
    let mut recent_files = use_signal(|| load_recent_files());
    let mut show_recent_files_popup = use_signal(|| false);

    // Page rotation state
    let mut page_rotations = use_signal(|| HashMap::<usize, RotationAngle>::new());

    // Bookmark state
    let mut current_bookmark = use_signal(|| -> Option<ReadingBookmark> { None });
    let mut show_bookmarks_popup = use_signal(|| false);

    // Position marker state
    let mut position_markers = use_signal(|| Vec::<PositionMarker>::new());
    let mut show_markers_popup = use_signal(|| false);
    let mut marker_mode = use_signal(|| false);

    // Memoized list (newest first)
    let recent_files_list = use_memo(move || recent_files());

    // Fetch PDF metadata when a file is selected
    let (total_pages, pdf_info) = use_memo(move || {
        let t = language().t();
        if let Some(path) = pdf_path() {
            pdf::get_pdf_info(&path.to_string_lossy()).unwrap_or((0, t.pdf_load_failed.to_string()))
        } else {
            (0, t.pdf_not_selected.to_string())
        }
    })();

    // Load PDF pages whenever a new PDF is selected
    use_effect(move || {
        if let Some(path) = pdf_path() {
            let should_load = loaded_pdf_path().as_ref() != Some(&path);

            if total_pages > 0 && !is_loading() && should_load {
                is_loading.set(true);
                page_cache.write().clear();
                error_message.set(String::new());

                let rotations = load_page_rotations(&path.to_string_lossy());
                page_rotations.set(rotations.clone());

                let bookmark = load_reading_bookmark(&path.to_string_lossy());
                current_bookmark.set(bookmark);

                let markers = load_position_markers(&path.to_string_lossy());
                position_markers.set(markers);

                spawn(async move {
                    // Prioritize loading the first 3 pages
                    for page_idx in 0..3.min(total_pages) {
                        let rotation = rotations.get(&page_idx).copied().unwrap_or(RotationAngle::None);
                        if let Ok(page_data) = render_pdf_page_with_text(&path.to_string_lossy(), page_idx, rotation) {
                            if page_data.page_index != page_idx {
                                eprintln!("CRITICAL: Page data contamination detected in priority load! Expected page {}, got page {}", page_idx, page_data.page_index);
                                continue;
                            }
                            page_cache.write().insert(page_idx, page_data);
                        }
                    }

                    // Load remaining pages in parallel batches sized by available CPU cores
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
                                    eprintln!("CRITICAL: Page data contamination detected! Expected page {}, got page {}", page_idx, page_data.page_index);
                                    continue;
                                }
                                page_cache.write().insert(page_idx, page_data);
                            }
                        }

                        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
                    }

                    is_loading.set(false);
                    loaded_pdf_path.set(Some(path));
                });
            }
        }
    });

    // Collect rendered pages in order
    let rendered_pages = use_memo(move || {
        let mut pages = Vec::new();
        for page_idx in 0..total_pages {
            if let Some(page_data) = page_cache().get(&page_idx) {
                if page_data.page_index != page_idx {
                    println!("WARNING: Page data mismatch detected! Expected page {}, got page {}", page_idx, page_data.page_index);
                    continue;
                }
                pages.push((page_idx, page_data.clone()));
            }
        }
        pages
    });

    let lang = language();
    let t = lang.t();
    let current_theme = theme();
    let zoom = zoom_percent();
    let page_max_width = (800.0 * (zoom as f64 / 100.0)).round();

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
                loaded_pdf_path.set(None);
                is_loading.set(false);
            }
        });
    };

    rsx! {
        head {
            style { {include_str!("../assets/style.css")} }
        }
        div {
            class: "app",
            "data-theme": "{current_theme.as_str()}",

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
                                    "{lang.pages_loaded(total_pages)}"
                                }
                            }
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
                            onclick: move |_| marker_mode.set(!marker_mode()),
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
                                    loaded_pdf_path.set(None);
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
                                loaded_pdf_path.set(None);
                                is_loading.set(false);
                                marker_mode.set(false);
                                error_message.set(String::new());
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

            if !error_message().is_empty() {
                div { class: "error-banner", "{error_message()}" }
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
                        for (page_idx, page_data) in rendered_pages.read().iter() {
                            div {
                                key: "{page_idx}",
                                class: "page-container",
                                div { class: "page-header",
                                    span { class: "page-number", "{lang.page_label(page_idx + 1)}" }
                                    button {
                                        class: "page-action-btn",
                                        title: "{t.rotate_page_title}",
                                        onclick: {
                                            let page_idx = *page_idx;
                                            move |_| {
                                                if let Some(path) = pdf_path() {
                                                    let current_rotation = page_rotations().get(&page_idx).copied().unwrap_or(RotationAngle::None);
                                                    let new_rotation = current_rotation.next();
                                                    page_rotations.write().insert(page_idx, new_rotation);
                                                    let _ = save_page_rotations(&path.to_string_lossy(), page_rotations());

                                                    let path_clone = path.clone();
                                                    spawn(async move {
                                                        if let Ok(page_data) = render_pdf_page_with_text(&path_clone.to_string_lossy(), page_idx, new_rotation) {
                                                            page_cache.write().insert(page_idx, page_data);
                                                        }
                                                    });
                                                }
                                            }
                                        },
                                        IconRotateCw { size: 14 }
                                    }
                                    button {
                                        class: if current_bookmark().map_or(false, |b| b.current_page == *page_idx) {
                                            "page-action-btn is-bookmarked"
                                        } else {
                                            "page-action-btn"
                                        },
                                        title: "{t.bookmark_page_title}",
                                        onclick: {
                                            let page_idx = *page_idx;
                                            move |_| {
                                                if let Some(path) = pdf_path() {
                                                    let path_str = path.to_string_lossy().to_string();
                                                    let is_currently_bookmarked = current_bookmark()
                                                        .map_or(false, |b| b.current_page == page_idx);

                                                    if is_currently_bookmarked {
                                                        let _ = delete_reading_bookmark(&path_str);
                                                        current_bookmark.set(None);
                                                    } else {
                                                        let bookmark = ReadingBookmark {
                                                            pdf_path: path_str.clone(),
                                                            current_page: page_idx,
                                                            total_pages,
                                                            last_read_time: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),
                                                            reading_progress: (page_idx + 1) as f32 / total_pages as f32,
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
                                            filled: current_bookmark().map_or(false, |b| b.current_page == *page_idx),
                                        }
                                    }
                                }

                                div {
                                    class: "page-wrapper",
                                    id: "page-wrapper-{page_idx}",
                                    style: format!(
                                        "max-width: {}px; cursor: {};",
                                        page_max_width,
                                        if marker_mode() { "crosshair" } else { "default" }
                                    ),
                                    onclick: {
                                        let page_idx = *page_idx;
                                        move |evt| {
                                            if marker_mode() {
                                                if let Some(path) = pdf_path() {
                                                    let coords = evt.data().element_coordinates();
                                                    let (actual_width, actual_height) = if let Some(page_data) = page_cache().get(&page_idx) {
                                                        (page_data.page_width, page_data.page_height)
                                                    } else {
                                                        (1000.0, 1294.0)
                                                    };

                                                    let display_width = 800.0 * (zoom_percent() as f64 / 100.0);
                                                    let display_height = display_width * (actual_height as f64 / actual_width as f64);

                                                    let x = (coords.x / display_width).clamp(0.0, 1.0);
                                                    let y = (coords.y / display_height).clamp(0.0, 1.0);

                                                    let marker = PositionMarker::new(page_idx, x as f32, y as f32, String::new());
                                                    let _ = save_position_marker(&path.to_string_lossy(), marker);

                                                    let markers = load_position_markers(&path.to_string_lossy());
                                                    position_markers.set(markers);
                                                }
                                            }
                                        }
                                    },
                                    img {
                                        src: "{page_data.image_data}",
                                        alt: "PDF Page {page_idx + 1}",
                                        class: "pdf-page",
                                    }
                                    div {
                                        class: "text-overlay",
                                        id: "text-overlay-{page_idx}",
                                        for (text_idx, text_elem) in page_data.text_elements.iter().enumerate() {
                                            span {
                                                key: "p{page_idx}t{text_idx}",
                                                class: "selectable-text",
                                                "data-page": "{page_idx}",
                                                "data-text-idx": "{text_idx}",
                                                style: "left: {text_elem.bounds.x / page_data.page_width * 100.0}%; top: {text_elem.bounds.y / page_data.page_height * 100.0}%; width: {text_elem.bounds.width / page_data.page_width * 100.0}%; height: {text_elem.bounds.height / page_data.page_height * 100.0}%; font-size: {(text_elem.font_size / page_data.page_height * 100.0).max(0.8)}%;",
                                                "{text_elem.text} "
                                            }
                                        }
                                    }
                                    div { class: "marker-overlay",
                                        for marker in position_markers().iter().filter(|m| m.page_index == *page_idx) {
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

            // Modals inside .app so they inherit [data-theme] tokens
            if show_bookmarks_popup() {
                bookmarks_popup {
                    show_bookmarks_popup: show_bookmarks_popup,
                    pdf_path: pdf_path,
                    page_cache: page_cache,
                    loaded_pdf_path: loaded_pdf_path,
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
                    loaded_pdf_path: loaded_pdf_path,
                    is_loading: is_loading,
                    language: language,
                }
            }
        }
    }
}
