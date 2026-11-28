use dioxus::prelude::*;
use std::path::PathBuf;
use crate::i18n::Language;
use crate::ui::icons::{IconMapPin, IconTrash, IconX};
use crate::{PositionMarker, load_position_markers, delete_position_marker};

#[component]
pub fn markers_popup(
    show_markers_popup: Signal<bool>,
    position_markers: Signal<Vec<PositionMarker>>,
    pdf_path: Signal<Option<PathBuf>>,
    language: Signal<Language>,
) -> Element {
    let lang = language();
    let t = lang.t();
    let markers = position_markers();

    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| {
                show_markers_popup.set(false);
            },
            div {
                class: "modal-card",
                onclick: move |e| {
                    e.stop_propagation();
                },

                div { class: "modal-header",
                    h2 { class: "modal-title",
                        IconMapPin { size: 17 }
                        "{lang.markers_title(markers.len())}"
                    }
                    button {
                        class: "btn btn-ghost btn-icon",
                        title: "{t.close_btn}",
                        onclick: move |_| {
                            show_markers_popup.set(false);
                        },
                        IconX { size: 16 }
                    }
                }

                div { class: "modal-body",
                    if markers.is_empty() {
                        div { class: "empty-state", "{t.markers_empty}" }
                    } else {
                        for marker in markers.iter() {
                            div {
                                key: "{marker.id}",
                                class: "modal-item",

                                div {
                                    class: "modal-item-main",
                                    style: "cursor: pointer;",
                                    title: "{t.marker_click_to_jump}",
                                    onclick: {
                                        let page_index = marker.page_index;
                                        move |_| {
                                            show_markers_popup.set(false);
                                            let page_id = format!("page-wrapper-{}", page_index);
                                            println!("Scrolling to page {} with ID: {}", page_index + 1, page_id);

                                            eval(&format!(
                                                r#"
                                                setTimeout(() => {{
                                                    const element = document.getElementById('{}');
                                                    if (element) {{
                                                        element.scrollIntoView({{
                                                            behavior: 'smooth',
                                                            block: 'start'
                                                        }});
                                                        console.log('Marker scroll executed: page {}');
                                                    }} else {{
                                                        console.log('Element not found: {}');
                                                    }}
                                                }}, 200);
                                                "#,
                                                page_id, page_index + 1, page_id
                                            ));
                                        }
                                    },
                                    div { class: "modal-item-title",
                                        "{lang.marker_page_title(marker.page_index + 1)}"
                                    }
                                    div { class: "modal-item-sub",
                                        "{lang.marker_position(marker.x * 100.0, marker.y * 100.0)}"
                                    }
                                    div { class: "modal-item-meta",
                                        "{lang.created_at(&marker.created_at)}"
                                    }
                                }

                                div { class: "modal-item-actions",
                                    button {
                                        class: "btn btn-subtle",
                                        onclick: {
                                            let page_index = marker.page_index;
                                            move |_| {
                                                show_markers_popup.set(false);
                                                let page_id = format!("page-wrapper-{}", page_index);
                                                println!("Scrolling to page {} with ID: {}", page_index + 1, page_id);

                                                eval(&format!(
                                                    r#"
                                                    setTimeout(() => {{
                                                        const element = document.getElementById('{}');
                                                        if (element) {{
                                                            element.scrollIntoView({{
                                                                behavior: 'smooth',
                                                                block: 'start'
                                                            }});
                                                            console.log('Marker scroll executed: page {}');
                                                        }} else {{
                                                            console.log('Element not found: {}');
                                                        }}
                                                    }}, 200);
                                                    "#,
                                                    page_id, page_index + 1, page_id
                                                ));
                                            }
                                        },
                                        "{lang.go_to_page(marker.page_index + 1)}"
                                    }
                                    button {
                                        class: "btn btn-danger-ghost btn-icon",
                                        title: "{t.delete_btn}",
                                        onclick: {
                                            let marker_id = marker.id.clone();
                                            move |_| {
                                                if let Some(path) = pdf_path() {
                                                    let _ = delete_position_marker(&path.to_string_lossy(), &marker_id);
                                                    let updated = load_position_markers(&path.to_string_lossy());
                                                    position_markers.set(updated);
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
