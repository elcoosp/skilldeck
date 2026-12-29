//! Strongly typed result for the `loadSkill` built-in tool.

use serde::{Deserialize, Serialize};

/// Format of the skill content returned by `loadSkill`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SkillContentFormat {
    /// Plain text (markdown) content.
    #[default]
    Text,
    /// Toon-encoded content.
    Toon,
}

/// Result returned by the `loadSkill` tool.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadSkillResult {
    /// Name of the skill that was loaded.
    pub loaded: String,
    /// The skill content (may be Toon-encoded).
    pub content: String,
    /// Format of the content.
    #[serde(default)]
    pub format: SkillContentFormat,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_defaults_to_text() {
        let result: LoadSkillResult =
            serde_json::from_str(r#"{"loaded":"x","content":"y"}"#).unwrap();
        assert_eq!(result.format, SkillContentFormat::Text);
    }

    #[test]
    fn toon_format_round_trips() {
        let result = LoadSkillResult {
            loaded: "x".into(),
            content: "y".into(),
            format: SkillContentFormat::Toon,
        };
        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"format\":\"toon\""));
        let back: LoadSkillResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back.format, SkillContentFormat::Toon);
    }
}
