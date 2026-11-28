use crate::types::TextElement;

pub fn filter_overlapping_text(text_elements: Vec<TextElement>, _page_index: usize) -> Vec<TextElement> {
    let mut filtered_elements = Vec::new();

    for element in text_elements {
        let text = element.text.trim();

        // Skip empty or single-character strings
        if text.is_empty() || text.len() < 2 {
            continue;
        }

        // Skip short numeric-only strings (e.g., page numbers)
        if text.len() <= 3 && text.chars().all(|c| c.is_numeric()) {
            continue;
        }

        // Duplicate check: see if the same or containing text already exists
        let is_duplicate = filtered_elements.iter().any(|existing: &TextElement| {
            let existing_text = existing.text.trim();

            // Exact match
            if existing_text == text {
                return true;
            }

            // If one contains the other, keep the longer string
            if text.len() > existing_text.len() && text.contains(existing_text) {
                return false; // New element is longer; it will replace the shorter one
            }

            if existing_text.len() > text.len() && existing_text.contains(text) {
                return true; // Existing element is longer; skip the new one
            }

            false
        });

        if !is_duplicate {
            // Remove shorter existing elements contained within the new text
            filtered_elements.retain(|existing| {
                let existing_text = existing.text.trim();
                !(text.len() > existing_text.len() && text.contains(existing_text))
            });

            filtered_elements.push(element);
        }
    }

    filtered_elements
}
