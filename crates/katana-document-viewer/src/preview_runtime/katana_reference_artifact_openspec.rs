use super::reference_parity::OpenSpecRequirementParity;

pub(crate) const OPENSPEC_REQUIREMENT_PARITY: &[OpenSpecRequirementParity] = &[
    OpenSpecRequirementParity::new(
        "KUC viewerでMarkdownを表示しなければならない",
        &["storybook-content-check-core", "storybook-score-check"],
    ),
    OpenSpecRequirementParity::new(
        "viewerはSPAではなく単一instanceとして扱われなければならない",
        &[
            "storybook-entrypoint-check",
            "storybook-window-smoke",
            "storybook-performance-check-core",
        ],
    ),
    OpenSpecRequirementParity::new(
        "viewerはviewport駆動でlayoutしなければならない",
        &[
            "storybook-scroll-resize-contract-check",
            "storybook-slideshow-check-core",
        ],
    ),
    OpenSpecRequirementParity::new(
        "external artifactは並列load可能なassetとして扱われなければならない",
        &[
            "storybook-diagram-load-check-core",
            "storybook-window-diagram-screenshot-smoke",
            "storybook-window-drawio-diagram-screenshot-smoke",
            "storybook-performance-check-core",
        ],
    ),
    OpenSpecRequirementParity::new(
        "Markdown viewer はDocument modeとSlideshow modeを切り替えられなければならない",
        &[
            "storybook-slideshow-check-core",
            "storybook-slideshow-screenshot-smoke",
            "storybook-window-slideshow-screenshot-smoke",
            "storybook-performance-check-core",
        ],
    ),
    OpenSpecRequirementParity::new(
        "hit-test metadataでKMM位置へ戻れなければならない",
        &[
            "storybook-interaction-check-core",
            "storybook-coordinate-contract-check-core",
        ],
    ),
    OpenSpecRequirementParity::new(
        "KMM AST由来の目次を表示しなければならない",
        &[
            "storybook-toc-check-core",
            "storybook-interaction-check-core",
        ],
    ),
    OpenSpecRequirementParity::new(
        "検索hitをhighlightしjumpできなければならない",
        &["storybook-search-check-core"],
    ),
    OpenSpecRequirementParity::new(
        "hover / selection / media controls をinteraction設定で制御しなければならない",
        &[
            "storybook-hover-contract-check-core",
            "storybook-selection-contract-check-core",
            "storybook-window-selection-screenshot-smoke",
            "storybook-media-control-clickability-check-full-core",
            "storybook-window-diagram-screenshot-smoke",
            "storybook-window-drawio-diagram-screenshot-smoke",
        ],
    ),
    OpenSpecRequirementParity::new(
        "表示テキストは選択とclipboard copyができなければならない",
        &[
            "storybook-selection-contract-check-core",
            "storybook-selection-screenshot-smoke",
            "storybook-window-selection-screenshot-smoke",
            "storybook-clipboard-smoke",
            "storybook-clipboard-keyboard-smoke",
            "storybook-clipboard-drag-smoke",
        ],
    ),
    OpenSpecRequirementParity::new(
        "unresolved metadataを本文から消してはならない",
        &["storybook-unresolved-metadata-check-core"],
    ),
];
