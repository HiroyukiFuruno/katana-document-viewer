use super::{KucNodeFactory, UiDimension, UiNode};
use katana_ui_core_storybook::{UiTreeRenderArea, UiTreeSurfaceHost};

impl<'a> KucNodeFactory<'a> {
    pub(crate) fn with_list_host(mut self, host: Option<&'a UiTreeSurfaceHost>) -> Self {
        self.list_host = host;
        self
    }

    pub(super) fn measured_list_row(&self, row: UiNode) -> UiNode {
        let Some(host) = self.list_host else {
            return row;
        };
        if !cfg!(any(target_os = "linux", target_os = "windows")) || self.export_surface {
            return row;
        }
        // 画面外では各行の高さが整数に丸められる。表示中の行と操作領域にも
        // 同じ実測高を渡し、折り返しを残したままスクロール位置による差をなくす。
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: self.content_width as usize,
            height: usize::from(u16::MAX),
            scroll_y: 0.0,
        };
        let height = host
            .document_node_hits(&row, area)
            .iter()
            .map(|hit| hit.rect.y.saturating_add(hit.rect.height))
            .max();
        match height.and_then(|value| u16::try_from(value).ok()) {
            Some(value) if value > 0 => row.height(UiDimension::Px(value)),
            _ => {
                *self.measurement_error.borrow_mut() =
                    Some(format!("invalid KUC list row height: {height:?}"));
                row
            }
        }
    }
}
