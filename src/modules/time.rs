use jiff::Timestamp;
use jiff::civil::Time;
use jiff::tz::TimeZone;

use crate::module_trait::{Module, ModuleContext};

pub(crate) struct TimeModule;

/// Reads `/etc/localtime` directly when `TZ` is unset. `TimeZone::system()`
/// resolves that file's zone name through jiff's zoneinfo database, which scans
/// every installed zone and made each prompt about 1.7 ms slower.
fn local_time_zone() -> TimeZone {
    if std::env::var_os("TZ").is_none()
        && let Ok(data) = std::fs::read("/etc/localtime")
        && let Ok(time_zone) = TimeZone::tzif("localtime", &data)
    {
        return time_zone;
    }
    TimeZone::system()
}

fn format_time(time: Time) -> String {
    time.strftime("%I:%M%p").to_string()
}

impl Module for TimeModule {
    fn render(&self, context: &ModuleContext) -> Option<String> {
        let formatted = format_time(Timestamp::now().to_zoned(local_time_zone()).time());

        if context.no_color {
            Some(format!("[{formatted}] "))
        } else {
            use crate::style::{AnsiStyle, Color};
            let style = AnsiStyle::new(Color::Yellow, false);
            Some(format!(
                "{}[{}]{} ",
                style.start_codes(),
                formatted,
                AnsiStyle::RESET
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midnight_uses_twelve_hour_format() {
        let midnight = jiff::civil::time(0, 0, 0, 0);
        assert_eq!(format_time(midnight), "12:00AM");
    }

    #[test]
    fn noon_uses_twelve_hour_format() {
        let noon = jiff::civil::time(12, 0, 0, 0);
        assert_eq!(format_time(noon), "12:00PM");
    }

    #[test]
    fn rendered_time_uses_plain_bracketed_output_without_color() {
        let result = TimeModule.render(&ModuleContext {
            no_color: true,
            ..ModuleContext::default()
        });

        let output = result.expect("time always renders");
        assert!(output.starts_with('['));
        assert!(output.ends_with("] "));
        assert!(!output.contains('\u{1b}'));
    }
}
