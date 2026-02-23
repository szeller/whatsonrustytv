use colored::Colorize;

/// Trait for applying text styles (colors, bold, dim).
pub trait StyleService: Send + Sync {
    fn bold(&self, text: &str) -> String;
    fn dim(&self, text: &str) -> String;
    fn green(&self, text: &str) -> String;
    fn yellow(&self, text: &str) -> String;
    fn bold_cyan(&self, text: &str) -> String;
    fn magenta(&self, text: &str) -> String;
}

/// Production style service using the `colored` crate.
pub struct ColoredStyle;

impl StyleService for ColoredStyle {
    fn bold(&self, text: &str) -> String {
        text.bold().to_string()
    }
    fn dim(&self, text: &str) -> String {
        text.dimmed().to_string()
    }
    fn green(&self, text: &str) -> String {
        text.green().to_string()
    }
    fn yellow(&self, text: &str) -> String {
        text.yellow().to_string()
    }
    fn bold_cyan(&self, text: &str) -> String {
        text.bold().cyan().to_string()
    }
    fn magenta(&self, text: &str) -> String {
        text.magenta().to_string()
    }
}

/// Plain style service (no-op) for testing and --no-color mode.
pub struct PlainStyle;

impl StyleService for PlainStyle {
    fn bold(&self, text: &str) -> String {
        text.to_string()
    }
    fn dim(&self, text: &str) -> String {
        text.to_string()
    }
    fn green(&self, text: &str) -> String {
        text.to_string()
    }
    fn yellow(&self, text: &str) -> String {
        text.to_string()
    }
    fn bold_cyan(&self, text: &str) -> String {
        text.to_string()
    }
    fn magenta(&self, text: &str) -> String {
        text.to_string()
    }
}
