// src-tauri/skilldeck-core/src/markdown/theme.rs
use super::error::MarkdownError;
use parking_lot::RwLock;
use std::sync::Arc;
use syntect::highlighting::{Theme, ThemeSet};

#[derive(Clone)]
pub struct SharedTheme(Arc<RwLock<Theme>>);

impl SharedTheme {
    pub fn from_name(name: &str) -> Result<Self, MarkdownError> {
        let ts = ThemeSet::load_defaults();
        let theme = ts
            .themes
            .get(name)
            .ok_or_else(|| MarkdownError::ThemeLoad(format!("theme '{}' not found", name)))?
            .clone();
        Ok(Self(Arc::new(RwLock::new(theme))))
    }

    pub fn from_file(path: &std::path::Path) -> Result<Self, MarkdownError> {
        let theme =
            ThemeSet::get_theme(path).map_err(|e| MarkdownError::InvalidTheme(e.to_string()))?;
        Ok(Self(Arc::new(RwLock::new(theme))))
    }

    pub fn swap_from_name(&self, name: &str) -> Result<(), MarkdownError> {
        let ts = ThemeSet::load_defaults();
        let theme = ts
            .themes
            .get(name)
            .ok_or_else(|| MarkdownError::ThemeLoad(format!("theme '{}' not found", name)))?
            .clone();
        *self.0.write() = theme;
        Ok(())
    }

    pub fn swap_from_file(&self, path: &std::path::Path) -> Result<(), MarkdownError> {
        let theme =
            ThemeSet::get_theme(path).map_err(|e| MarkdownError::InvalidTheme(e.to_string()))?;
        *self.0.write() = theme;
        Ok(())
    }

    pub fn generate_css(&self) -> String {
        let theme = self.0.read();
        syntect::html::css_for_theme_with_class_style(&theme, syntect::html::ClassStyle::Spaced)
            .unwrap_or_default()
    }

    pub fn with_theme<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&Theme) -> R,
    {
        f(&self.0.read())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn loads_default_theme_and_generates_css() {
        let theme = SharedTheme::from_name("base16-ocean.dark").unwrap();
        assert!(!theme.generate_css().is_empty());
        assert!(theme.with_theme(|t| t.name.is_some()));
    }

    #[test]
    fn unknown_theme_name_errors() {
        let err = SharedTheme::from_name("does-not-exist")
            .err()
            .expect("expected unknown theme error");
        assert!(matches!(err, MarkdownError::ThemeLoad(msg) if msg.contains("does-not-exist")));
    }

    #[test]
    fn swap_replaces_theme_and_rejects_unknown_name() {
        let theme = SharedTheme::from_name("base16-ocean.dark").unwrap();
        let before = theme.with_theme(|t| t.name.clone());

        theme.swap_from_name("base16-eighties.dark").unwrap();
        let after = theme.with_theme(|t| t.name.clone());
        assert_ne!(before, after);

        let err = theme.swap_from_name("missing-theme").unwrap_err();
        assert!(matches!(err, MarkdownError::ThemeLoad(_)));
        assert_eq!(theme.with_theme(|t| t.name.clone()), after);
    }

    #[test]
    fn missing_theme_file_errors() {
        let missing = Path::new("/definitely/missing-theme.tmTheme");
        assert!(matches!(
            SharedTheme::from_file(missing)
                .err()
                .expect("expected invalid theme file"),
            MarkdownError::InvalidTheme(_)
        ));
        let theme = SharedTheme::from_name("base16-ocean.dark").unwrap();
        assert!(matches!(
            theme.swap_from_file(missing).unwrap_err(),
            MarkdownError::InvalidTheme(_)
        ));
    }
}
