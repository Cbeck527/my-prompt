use serde::Deserialize;
use std::path::PathBuf;

/// Session information received from Claude Code's status-line input.
#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct ClaudeSession {
    pub(crate) model_name: String,
    /// Reasoning effort level, absent for models without effort support.
    pub(crate) effort: Option<String>,
    pub(crate) context_used: u64,
    pub(crate) context_total: u64,
    pub(crate) percentage: u8,
    /// Five-hour rate-limit usage, present only for claude.ai subscribers.
    pub(crate) five_hour_percentage: Option<u8>,
    /// Seven-day rate-limit usage, present only for claude.ai subscribers.
    pub(crate) seven_day_percentage: Option<u8>,
    /// Claude's current working directory, which can differ from this process's.
    pub(crate) current_dir: Option<PathBuf>,
}

#[derive(Deserialize)]
struct ClaudeInput {
    model: ClaudeModel,
    context_window: ClaudeContextWindow,
    workspace: Option<ClaudeWorkspace>,
    effort: Option<ClaudeEffort>,
    #[serde(default)]
    rate_limits: ClaudeRateLimits,
}

#[derive(Deserialize)]
struct ClaudeModel {
    display_name: String,
}

#[derive(Deserialize)]
struct ClaudeContextWindow {
    /// Input, cache-creation, and cache-read tokens from the latest response.
    total_input_tokens: u64,
    context_window_size: u64,
    used_percentage: Option<f64>,
}

#[derive(Deserialize)]
struct ClaudeWorkspace {
    current_dir: PathBuf,
}

#[derive(Deserialize)]
struct ClaudeEffort {
    level: String,
}

#[derive(Default, Deserialize)]
struct ClaudeRateLimits {
    five_hour: Option<ClaudeRateLimit>,
    seven_day: Option<ClaudeRateLimit>,
}

#[derive(Deserialize)]
struct ClaudeRateLimit {
    used_percentage: f64,
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is rounded and clamped to 0 through 100 before conversion"
)]
fn whole_percentage(value: f64) -> u8 {
    value.round().clamp(0.0, 100.0) as u8
}

pub(crate) fn parse_json(input: &str) -> Option<ClaudeSession> {
    let parsed: ClaudeInput = serde_json::from_str(input).ok()?;
    let rate_limit_percentage = |window: Option<ClaudeRateLimit>| {
        window.map(|window| whole_percentage(window.used_percentage))
    };

    Some(ClaudeSession {
        model_name: parsed.model.display_name,
        effort: parsed.effort.map(|effort| effort.level),
        context_used: parsed.context_window.total_input_tokens,
        context_total: parsed.context_window.context_window_size,
        percentage: parsed
            .context_window
            .used_percentage
            .map_or(0, whole_percentage),
        five_hour_percentage: rate_limit_percentage(parsed.rate_limits.five_hour),
        seven_day_percentage: rate_limit_percentage(parsed.rate_limits.seven_day),
        current_dir: parsed.workspace.map(|workspace| workspace.current_dir),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(used_percentage: Option<f64>) -> String {
        serde_json::json!({
            "model": { "display_name": "Opus" },
            "workspace": { "current_dir": "/work/project" },
            "effort": { "level": "high" },
            "rate_limits": {
                "five_hour": { "used_percentage": 23.5, "resets_at": 1_738_425_600 },
                "seven_day": { "used_percentage": 41.2, "resets_at": 1_738_857_600 }
            },
            "context_window": {
                "total_input_tokens": 15_500,
                "total_output_tokens": 1_200,
                "context_window_size": 200_000,
                "used_percentage": used_percentage,
                "current_usage": {
                    "input_tokens": 8_500,
                    "output_tokens": 1_200,
                    "cache_creation_input_tokens": 5_000,
                    "cache_read_input_tokens": 2_000
                }
            }
        })
        .to_string()
    }

    #[test]
    fn valid_input_maps_to_a_session() {
        assert_eq!(
            parse_json(&input(Some(8.0))),
            Some(ClaudeSession {
                model_name: "Opus".to_owned(),
                effort: Some("high".to_owned()),
                context_used: 15_500,
                context_total: 200_000,
                percentage: 8,
                five_hour_percentage: Some(24),
                seven_day_percentage: Some(41),
                current_dir: Some(PathBuf::from("/work/project")),
            })
        );
    }

    #[test]
    fn percentage_is_rounded_and_clamped() {
        assert_eq!(
            parse_json(&input(Some(8.5))).map(|session| session.percentage),
            Some(9)
        );
        assert_eq!(
            parse_json(&input(Some(101.0))).map(|session| session.percentage),
            Some(100)
        );
        assert_eq!(
            parse_json(&input(Some(-1.0))).map(|session| session.percentage),
            Some(0)
        );
    }

    #[test]
    fn optional_fields_are_absent_early_in_a_session() {
        let input = serde_json::json!({
            "model": { "display_name": "Sonnet" },
            "context_window": {
                "total_input_tokens": 0,
                "context_window_size": 200_000,
                "used_percentage": null,
                "current_usage": null
            }
        })
        .to_string();

        assert_eq!(
            parse_json(&input),
            Some(ClaudeSession {
                model_name: "Sonnet".to_owned(),
                context_total: 200_000,
                ..ClaudeSession::default()
            })
        );
    }

    #[test]
    fn rate_limit_windows_are_independent() {
        let input = serde_json::json!({
            "model": { "display_name": "Opus" },
            "context_window": { "total_input_tokens": 0, "context_window_size": 200_000 },
            "rate_limits": { "seven_day": { "used_percentage": 99.6 } }
        })
        .to_string();
        let session = parse_json(&input).expect("valid input");

        assert_eq!(session.five_hour_percentage, None);
        assert_eq!(session.seven_day_percentage, Some(100));
    }

    #[test]
    fn malformed_or_incomplete_input_is_rejected() {
        assert!(parse_json("").is_none());
        assert!(parse_json("{not json}").is_none());
        assert!(parse_json(r#"{"model":{"display_name":"Opus"}}"#).is_none());
        assert!(
            parse_json(
                r#"{"model":{"display_name":"Opus"},"context_window":{"context_window_size":200000}}"#
            )
            .is_none()
        );
    }
}
