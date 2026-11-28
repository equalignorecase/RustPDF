use std::collections::HashMap;
use super::pdf::RotationAngle;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EditTool {
    #[default]
    None,
    Text,
    Highlight,
    Image,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragKind {
    Text,
    Highlight,
    Image,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DragState {
    pub kind: DragKind,
    pub id: String,
    pub page_index: usize,
    pub start_client_x: f64,
    pub start_client_y: f64,
    pub orig_x: f32,
    pub orig_y: f32,
    pub moved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemFont {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextAnnotation {
    pub id: String,
    pub page_index: usize,
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub font_size: f32,
    pub color_hex: String,
    pub font_name: String,
    pub font_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HighlightAnnotation {
    pub id: String,
    pub page_index: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color_hex: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageAnnotation {
    pub id: String,
    pub page_index: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub image_path: String,
    pub preview_data_url: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PendingEdits {
    pub page_order: Vec<usize>,
    pub rotations: HashMap<usize, RotationAngle>,
    pub texts: Vec<TextAnnotation>,
    pub highlights: Vec<HighlightAnnotation>,
    pub images: Vec<ImageAnnotation>,
}

impl PendingEdits {
    pub fn has_changes(&self, original_page_count: usize) -> bool {
        let default_order: Vec<usize> = (0..original_page_count).collect();
        let order_changed = !self.page_order.is_empty() && self.page_order != default_order;
        let has_rotation = self.rotations.values().any(|&r| r != RotationAngle::None);
        order_changed
            || has_rotation
            || !self.texts.is_empty()
            || !self.highlights.is_empty()
            || !self.images.is_empty()
    }
}
