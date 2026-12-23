use crate::themes::{normalize_theme, DEFAULT_THEME};

pub const MIN_COUNT: i32 = -9999;
pub const MAX_COUNT: i32 = 9999;
pub const MIN_LIMIT: i32 = 1;
pub const MAX_LIMIT: i32 = 9999;
pub const DEFAULT_LIMIT: i32 = 20;

/// Active screen shown in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Counter,
    Info,
    Settings,
    Reset,
}

impl Screen {
    pub fn as_str(self) -> &'static str {
        match self {
            Screen::Counter => "counter",
            Screen::Info => "info",
            Screen::Settings => "settings",
            Screen::Reset => "reset",
        }
    }
}

/// Core counter state decoupled from DOM APIs for easy unit testing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterState {
    pub count: i32,
    pub limit_enabled: bool,
    pub limit_amount: i32,
    pub theme: String,
    pub screen: Screen,
}

impl Default for CounterState {
    fn default() -> Self {
        Self {
            count: 0,
            limit_enabled: false,
            limit_amount: DEFAULT_LIMIT,
            theme: DEFAULT_THEME.to_string(),
            screen: Screen::Counter,
        }
    }
}

impl CounterState {
    pub fn increment(&mut self) {
        self.count = clamp_count(self.count.saturating_add(1));
    }

    pub fn decrement(&mut self) {
        self.count = clamp_count(self.count.saturating_sub(1));
    }

    pub fn set_count(&mut self, value: i32) {
        self.count = clamp_count(value);
    }

    /// Resets only the count to zero, preserving theme and limit tracking configuration.
    pub fn reset_count(&mut self) {
        self.count = 0;
    }

    pub fn set_limit_enabled(&mut self, enabled: bool) {
        self.limit_enabled = enabled;
    }

    pub fn set_limit_amount(&mut self, amount: i32) {
        self.limit_amount = clamp_limit(amount);
    }

    pub fn set_theme(&mut self, theme: &str) {
        self.theme = normalize_theme(theme).to_string();
    }

    pub fn set_screen(&mut self, screen: Screen) {
        self.screen = screen;
    }

    /// Advisory remaining spaces before reaching the configured limit.
    /// Can be negative once count exceeds limit.
    pub fn available_spaces(&self) -> i32 {
        self.limit_amount - self.count
    }

    pub fn is_limit_reached(&self) -> bool {
        self.limit_enabled && self.available_spaces() <= 0
    }

    /// Returns the responsive typography class based on formatted string length
    /// (including minus sign for negative numbers).
    pub fn count_size_class(&self) -> &'static str {
        match self.count.to_string().len() {
            1 => "single-digit",
            2 => "two-digits",
            3 => "three-digits",
            4 => "four-digits",
            _ => "five-digits",
        }
    }
}

pub fn clamp_count(value: i32) -> i32 {
    value.clamp(MIN_COUNT, MAX_COUNT)
}

pub fn clamp_limit(value: i32) -> i32 {
    value.clamp(MIN_LIMIT, MAX_LIMIT)
}

/// Parses a count input string, returning `None` for intermediate typing states
/// like `""` or `"-"`. Clamps valid integers into `MIN_COUNT..=MAX_COUNT`.
pub fn parse_count_input(raw: &str) -> Option<i32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "-" {
        return None;
    }
    trimmed.parse::<i32>().ok().map(clamp_count)
}

/// Parses a limit amount string, clamping valid integers into `MIN_LIMIT..=MAX_LIMIT`.
pub fn parse_limit_input(raw: &str) -> Option<i32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<i32>().ok().map(clamp_limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::themes::{is_valid_theme, THEMES};

    #[test]
    fn defaults_match_simplecounter() {
        let state = CounterState::default();
        assert_eq!(state.count, 0);
        assert!(!state.limit_enabled);
        assert_eq!(state.limit_amount, 20);
        assert_eq!(state.theme, "#3c4e79");
        assert_eq!(state.screen, Screen::Counter);
    }

    #[test]
    fn increment_and_decrement_clamp_to_bounds() {
        let mut state = CounterState::default();
        state.set_count(9998);
        state.increment();
        assert_eq!(state.count, 9999);
        state.increment();
        assert_eq!(state.count, 9999);

        state.set_count(-9998);
        state.decrement();
        assert_eq!(state.count, -9999);
        state.decrement();
        assert_eq!(state.count, -9999);
    }

    #[test]
    fn set_count_clamps_out_of_range_values() {
        let mut state = CounterState::default();
        state.set_count(12345);
        assert_eq!(state.count, 9999);
        state.set_count(-10000);
        assert_eq!(state.count, -9999);
    }

    #[test]
    fn reset_preserves_theme_and_limit_settings() {
        let mut state = CounterState::default();
        state.set_count(42);
        state.set_theme("teal");
        state.set_limit_enabled(true);
        state.set_limit_amount(50);

        state.reset_count();
        assert_eq!(state.count, 0);
        assert_eq!(state.theme, "teal");
        assert!(state.limit_enabled);
        assert_eq!(state.limit_amount, 50);
    }

    #[test]
    fn limit_tracking_is_advisory_and_allows_negative_available() {
        let mut state = CounterState::default();
        state.set_limit_enabled(true);
        state.set_limit_amount(20);
        state.set_count(19);
        assert_eq!(state.available_spaces(), 1);
        assert!(!state.is_limit_reached());

        state.increment();
        assert_eq!(state.count, 20);
        assert_eq!(state.available_spaces(), 0);
        assert!(state.is_limit_reached());

        state.increment();
        assert_eq!(state.count, 21);
        assert_eq!(state.available_spaces(), -1);
        assert!(state.is_limit_reached());
    }

    #[test]
    fn count_size_class_handles_negative_sign() {
        let mut state = CounterState::default();
        state.set_count(0);
        assert_eq!(state.count_size_class(), "single-digit");
        state.set_count(-1);
        assert_eq!(state.count_size_class(), "two-digits");
        state.set_count(42);
        assert_eq!(state.count_size_class(), "two-digits");
        state.set_count(123);
        assert_eq!(state.count_size_class(), "three-digits");
        state.set_count(9999);
        assert_eq!(state.count_size_class(), "four-digits");
        state.set_count(-9999);
        assert_eq!(state.count_size_class(), "five-digits");
    }

    #[test]
    fn input_parsers_handle_edge_cases() {
        assert_eq!(parse_count_input(""), None);
        assert_eq!(parse_count_input("-"), None);
        assert_eq!(parse_count_input("abc"), None);
        assert_eq!(parse_count_input("12345"), Some(9999));
        assert_eq!(parse_count_input("-10000"), Some(-9999));
        assert_eq!(parse_count_input(" -7 "), Some(-7));

        assert_eq!(parse_limit_input(""), None);
        assert_eq!(parse_limit_input("0"), Some(1));
        assert_eq!(parse_limit_input("-5"), Some(1));
        assert_eq!(parse_limit_input("10000"), Some(9999));
        assert_eq!(parse_limit_input("25"), Some(25));
    }

    #[test]
    fn themes_table_has_24_entries_and_validates_default() {
        assert_eq!(THEMES.len(), 24);
        assert!(is_valid_theme("#3c4e79"));
        assert!(is_valid_theme("#1b2936")); // case-insensitive
        assert!(!is_valid_theme("#deadbe"));
    }
}
