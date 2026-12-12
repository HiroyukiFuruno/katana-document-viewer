use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfOutlineItem {
    pub title: String,
    pub level: usize,
    pub page_index: Option<usize>,
}
