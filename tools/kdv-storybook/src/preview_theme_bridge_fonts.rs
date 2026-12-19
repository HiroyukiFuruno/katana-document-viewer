use super::KucThemeBridge;
use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};
#[cfg(any(target_os = "windows", target_os = "linux"))]
use std::path::PathBuf;

impl KucThemeBridge {
    pub(super) fn katana_text_face_selection() -> PlatformTextFaceSelection {
        // KatanA はOSごとの候補列から最初に解決できる本文fontをprimaryにする。
        // WindowsだけSystemへ委譲するとYu Gothic候補を使わず、本文の行高がKatanAと乖離する。
        PlatformTextFaceSelection::FirstCandidate
    }

    pub(super) fn katana_text_raster_config() -> PlatformTextRasterConfig {
        let default = PlatformTextRasterConfig::default();

        // KUCの既定候補と異なるOSでは、KatanAのフォント優先順を使う。
        #[cfg(target_os = "windows")]
        {
            PlatformTextRasterConfig {
                proportional_candidates: Self::katana_windows_proportional_font_candidates(),
                monospace_candidates: Self::katana_windows_monospace_font_candidates(),
                ..default
            }
        }

        #[cfg(target_os = "linux")]
        {
            PlatformTextRasterConfig {
                proportional_candidates: Self::font_paths(&[
                    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
                    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                ]),
                monospace_candidates: Self::font_paths(&[
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                    "/usr/share/fonts/truetype/ubuntu/UbuntuMono-R.ttf",
                    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
                ]),
                ..default
            }
        }

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        default
    }

    #[cfg(target_os = "windows")]
    pub(super) fn katana_windows_proportional_font_candidates() -> Vec<PathBuf> {
        Self::font_paths(&[
            "C:/Windows/Fonts/YuGothR.ttc",
            "C:/Windows/Fonts/yugothic.ttf",
            "C:/Windows/Fonts/meiryo.ttc",
            "C:/Windows/Fonts/segoeui.ttf",
        ])
    }

    #[cfg(target_os = "windows")]
    pub(super) fn katana_windows_monospace_font_candidates() -> Vec<PathBuf> {
        Self::font_paths(&["C:/Windows/Fonts/consola.ttf", "C:/Windows/Fonts/cour.ttf"])
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub(super) fn font_paths(paths: &[&str]) -> Vec<PathBuf> {
        paths.iter().map(PathBuf::from).collect()
    }
}
