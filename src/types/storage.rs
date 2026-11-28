use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use super::pdf::RotationAngle;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecentFile {
    pub path: String,
    pub name: String,
    pub display_name: String,
    pub last_opened: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageRotations {
    pub pdf_path: String,
    pub rotations: HashMap<usize, RotationAngle>, // Page index -> rotation angle
    pub last_modified: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReadingBookmark {
    pub pdf_path: String,
    pub current_page: usize,    // Currently bookmarked page (0-based)
    pub total_pages: usize,     // Total number of pages in the PDF
    pub last_read_time: String, // Last read timestamp
    pub reading_progress: f32,  // Reading progress ratio (0.0-1.0)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PositionMarker {
    pub id: String,
    pub page_index: usize,  // Page index (0-based)
    pub x: f32,             // Relative X coordinate within page (0.0-1.0)
    pub y: f32,             // Relative Y coordinate within page (0.0-1.0)
    pub created_at: String, // Creation timestamp
    pub note: String,       // Optional note
}

impl PositionMarker {
    pub fn new(page_index: usize, x: f32, y: f32, note: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            page_index,
            x,
            y,
            created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            note,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PdfMarkers {
    pub pdf_path: String,
    pub markers: Vec<PositionMarker>,
    pub last_modified: String,
}
