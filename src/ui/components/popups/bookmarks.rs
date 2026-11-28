use dioxus::prelude::*;
use std::path::PathBuf;
use std::collections::HashMap;
use crate::i18n::Language;
use crate::ui::icons::{IconBookmark, IconTrash, IconX};
use crate::{get_all_reading_bookmarks, delete_reading_bookmark, add_recent_file, load_recent_files, RecentFile, PdfPageData, ReadingBookmark};

#[component]
pub fn bookmarks_popup(
    show_bookmarks_popup: Signal<bool>,
    pdf_path: Signal<Option<PathBuf>>,
    page_cache: Signal<HashMap<usize, PdfPageData>>,
    loaded_pdf_path: Signal<Option<PathBuf>>,
    is_loading: Signal<bool>,
    recent_files: Signal<Vec<RecentFile>>,
    current_bookmark: Signal<Option<ReadingBookmark>>,
    language: Signal<Language>,
) -> Element {
    let mut bookmarks = use_signal(|| get_all_reading_bookmarks());
    let lang = language();
    let t = lang.t();

    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| {
                show_bookmarks_popup.set(false);
            },
            div {
                class: "modal-card",
                onclick: move |e| {
                    e.stop_propagation();
                },

                div { class: "modal-header",
                    h2 { class: "modal-title",
                        IconBookmark { size: 17 }
                        "{lang.bookmarks_title(bookmarks.read().len())}"
                    }
                    button {
                        class: "btn btn-ghost btn-icon",
                        title: "{t.close_btn}",
                        onclick: move |_| {
                            show_bookmarks_popup.set(false);
                        },
                        IconX { size: 16 }
                    }
                }

                div { class: "modal-body",
                    if bookmarks.read().is_empty() {
                        div { class: "empty-state", "{t.bookmarks_empty}" }
                    } else {
                        for bookmark in bookmarks.read().iter() {
                            div {
                                key: "{bookmark.pdf_path}",
                                class: "modal-item",

                                div {
                                    class: "modal-item-main",
                                    style: "cursor: pointer;",
                                    onclick: {
                                        let bookmark_path = bookmark.pdf_path.clone();
                                        move |_| {
                                            let path = PathBuf::from(&bookmark_path);
                                            if path.exists() {
                                                let file_name = path.file_name()
                                                    .and_then(|n| n.to_str())
                                                    .unwrap_or("Unknown")
                                                    .to_string();
                                                let _ = add_recent_file(path.to_string_lossy().to_string(), file_name);
                                                recent_files.set(load_recent_files());
                                                pdf_path.set(Some(path));
                                                page_cache.write().clear();
                                                loaded_pdf_path.set(None);
                                                is_loading.set(false);
                                                show_bookmarks_popup.set(false);
                                            }
                                        }
                                    },
                                    div { class: "modal-item-title",
                                        {
                                            PathBuf::from(&bookmark.pdf_path)
                                                .file_name()
                                                .unwrap_or_default()
                                                .to_string_lossy()
                                                .to_string()
                                        }
                                    }
                                    div { class: "modal-item-sub",
                                        "{lang.bookmark_page_progress(bookmark.current_page + 1, bookmark.total_pages, (bookmark.reading_progress * 100.0) as u32)}"
                                    }
                                    div { class: "modal-item-meta",
                                        "{lang.last_read(&bookmark.last_read_time)}"
                                    }
                                }

                                div { class: "modal-item-actions",
                                    button {
                                        class: "btn btn-subtle",
                                        onclick: {
                                            let bookmark_page = bookmark.current_page;
                                            move |_| {
                                                show_bookmarks_popup.set(false);
                                                let page_id = format!("page-wrapper-{}", bookmark_page);
                                                println!("Scrolling to bookmarked page {} with ID: {}", bookmark_page + 1, page_id);

                                                eval(&format!(
                                                    r#"
                                                    setTimeout(() => {{
                                                        const element = document.getElementById('{}');
                                                        if (element) {{
                                                            element.scrollIntoView({{
                                                                behavior: 'smooth',
                                                                block: 'start'
                                                            }});
                                                            console.log('Bookmark scroll executed: page {}');
                                                        }} else {{
                                                            console.log('Bookmark scroll: element not found: {}');
                                                        }}
                                                    }}, 200);
                                                    "#,
                                                    page_id, bookmark_page + 1, page_id
                                                ));
                                            }
                                        },
                                        "{lang.go_to_page(bookmark.current_page + 1)}"
                                    }
                                    button {
                                        class: "btn btn-danger-ghost btn-icon",
                                        title: "{t.delete_btn}",
                                        onclick: {
                                            let bookmark_path = bookmark.pdf_path.clone();
                                            move |e| {
                                                e.stop_propagation();
                                                let _ = delete_reading_bookmark(&bookmark_path);
                                                bookmarks.set(get_all_reading_bookmarks());

                                                if let Some(current_path) = pdf_path() {
                                                    if current_path.to_string_lossy() == bookmark_path {
                                                        current_bookmark.set(None);
                                                    }
                                                }
                                            }
                                        },
                                        IconTrash { size: 15 }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
