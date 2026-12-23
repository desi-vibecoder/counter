/// Represents one of the 24 background color themes available in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// CSS color value applied to `--background-color` and `data-theme`.
    pub value: &'static str,
    /// Accessible label describing the theme.
    pub label: &'static str,
}

pub const DEFAULT_THEME: &str = "#3c4e79";

/// All 24 color themes in exact 6×4 grid order matching simplecounter.app.
pub const THEMES: &[Theme] = &[
    Theme { value: "#df6969", label: "Ochre theme" },
    Theme { value: "#c44d4d", label: "Terracotta Red theme" },
    Theme { value: "#ff2b9e", label: "Magenta" },
    Theme { value: "#a941c2", label: "Purple" },
    Theme { value: "blueviolet", label: "Blue Violet theme" },
    Theme { value: "rebeccapurple", label: "Rebecca Purple theme" },
    Theme { value: "darkslateblue", label: "Dark Slate Blue theme" },
    Theme { value: "#33337d", label: "Dark Blue theme" },
    Theme { value: "#3c4e79", label: "Neutral Blue theme" },
    Theme { value: "royalblue", label: "Royal Blue theme" },
    Theme { value: "#117feb", label: "Dodger Blue theme" },
    Theme { value: "steelblue", label: "Steel Blue theme" },
    Theme { value: "#607488", label: "Slate Gray theme" },
    Theme { value: "#00aeba", label: "Light Turquoise theme" },
    Theme { value: "#019395", label: "Turquoise theme" },
    Theme { value: "teal", label: "Teal theme" },
    Theme { value: "#39803b", label: "Teal Green theme" },
    Theme { value: "#236f40", label: "Emerald Green theme" },
    Theme { value: "#015350", label: "Deep Teal theme" },
    Theme { value: "#213c48", label: "Dark Teal theme" },
    Theme { value: "#1B2936", label: "Dark Slate theme" },
    Theme { value: "#161b22", label: "Dark Grey Blue theme" },
    Theme { value: "#13131f", label: "Near Black theme" },
    Theme { value: "black", label: "Black theme" },
];

/// Returns true if the given CSS color string matches one of the built-in themes.
pub fn is_valid_theme(value: &str) -> bool {
    THEMES.iter().any(|t| t.value.eq_ignore_ascii_case(value))
}

/// Resolves a stored theme value to its canonical entry, falling back to `DEFAULT_THEME`.
pub fn normalize_theme(value: &str) -> &'static str {
    THEMES
        .iter()
        .find(|t| t.value.eq_ignore_ascii_case(value))
        .map(|t| t.value)
        .unwrap_or(DEFAULT_THEME)
}
