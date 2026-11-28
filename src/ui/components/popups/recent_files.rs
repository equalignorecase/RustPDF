use dioxus::prelude::*;
use std::path::PathBuf;
use std::collections::HashMap;
use crate::i18n::Language;
use crate::ui::icons::{IconClock, IconX};
use crate::{RecentFile, load_recent_files, add_recent_file, PdfPageData};

#[component]
pub fn recent_files_popup(
    show_recent_files_popup: Signal<bool>,
    recent_files_list: Memo<Vec<RecentFile>>,
    recent_files: Signal<Vec<RecentFile>>,
    pdf_path: Signal<Option<PathBuf>>,
    page_cache: Signal<HashMap<usize, PdfPageData>>,
    loaded_pdf_path: Signal<Option<PathBuf>>,
    is_loading: Signal<bool>,
    language: Signal<Language>,
) -> Element {
    let lang = language();
    let t = lang.t();

    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| {
                show_recent_files_popup.set(false);
            },
            div {
                class: "modal-card",
                onclick: move |e| {
                    e.stop_propagation();
                },

                div { class: "modal-header",
                    h2 { class: "modal-title",
                        IconClock { size: 17 }
                        "{lang.recent_files_title(recent_files_list().len())}"
                    }
                    button {
                        class: "btn btn-ghost btn-icon",
                        title: "{t.close_btn}",
                        onclick: move |_| {
                            show_recent_files_popup.set(false);
                        },
                        IconX { size: 16 }
                    }
                }

                div { class: "modal-body",
                    if recent_files_list().is_empty() {
                        div { class: "empty-state", "{t.recent_files_empty}" }
                    } else {
                        for (_index, recent_file) in recent_files_list().iter().enumerate() {
                            div {
                                key: "{recent_file.path}",
                                class: "modal-item is-clickable",
                                onclick: {
                                    let file_path = PathBuf::from(recent_file.path.clone());
                                    move |_| {
                                        if file_path.exists() {
                                            let file_name = file_path.file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("Unknown")
                                                .to_string();
                                            let _ = add_recent_file(file_path.to_string_lossy().to_string(), file_name);
                                            recent_files.set(load_recent_files());
                                            pdf_path.set(Some(file_path.clone()));
                                            page_cache.write().clear();
                                            loaded_pdf_path.set(None);
                                            is_loading.set(false);
                                            show_recent_files_popup.set(false);
                                        }
                                    }
                                },
                                div { class: "modal-item-main",
                                    div { class: "modal-item-title", "{recent_file.display_name}" }
                                    div { class: "modal-item-sub", "{recent_file.path}" }
                                    div { class: "modal-item-meta", "{lang.last_opened(&recent_file.last_opened)}" }
                                }
                                if !PathBuf::from(&recent_file.path).exists() {
                                    span { class: "badge-danger", "{t.file_not_found}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
