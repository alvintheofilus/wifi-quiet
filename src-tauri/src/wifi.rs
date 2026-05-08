use std::process::Command;

#[derive(Debug, thiserror::Error)]
pub enum WifiError {
    #[error("failed to run netsh: {0}")]
    Io(#[from] std::io::Error),
    #[error("netsh exited with code {code}: {message}")]
    NetshFailed { code: i32, message: String },
    #[error("could not determine autoconfig state from netsh output")]
    ParseFailed,
}

/// Returns whether WLAN AutoConfig is currently enabled on the "Wi-Fi" interface.
pub fn get_autoconfig_state() -> Result<bool, WifiError> {
    let out = Command::new("netsh")
        .args(["wlan", "show", "settings"])
        .output()?;
    parse_autoconfig_state(&String::from_utf8_lossy(&out.stdout))
}

/// Enables or disables WLAN AutoConfig on the "Wi-Fi" interface.
pub fn set_autoconfig(enabled: bool) -> Result<(), WifiError> {
    let val = if enabled { "yes" } else { "no" };
    let out = Command::new("netsh")
        .args([
            "wlan",
            "set",
            "autoconfig",
            &format!("enabled={val}"),
            "interface=Wi-Fi",
        ])
        .output()?;
    if !out.status.success() {
        let code = out.status.code().unwrap_or(-1);
        let message = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return Err(WifiError::NetshFailed { code, message });
    }
    Ok(())
}

fn parse_autoconfig_state(output: &str) -> Result<bool, WifiError> {
    for line in output.lines() {
        let l = line.to_lowercase();
        if !(l.contains("autoconfig") || (l.contains("auto") && l.contains("config"))) {
            continue;
        }
        // Format A: "Allow auto configuration : Yes/No/Enabled/Disabled"
        if let Some(value_part) = l.split(':').nth(1) {
            let v = value_part.trim();
            if v.starts_with("yes") || v.starts_with("enabled") {
                return Ok(true);
            }
            if v.starts_with("no") || v.starts_with("disabled") {
                return Ok(false);
            }
        }
        // Format B: "Auto configuration logic is enabled/disabled on interface …"
        if l.contains(" is enabled") {
            return Ok(true);
        }
        if l.contains(" is disabled") {
            return Ok(false);
        }
    }
    Err(WifiError::ParseFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_enabled_yes() {
        let out = "Auto configuration settings\r\n---\r\nAllow auto configuration     : Yes\r\n";
        assert_eq!(parse_autoconfig_state(out).unwrap(), true);
    }

    #[test]
    fn parse_disabled_no() {
        let out = "Auto configuration settings\r\n---\r\nAllow auto configuration     : No\r\n";
        assert_eq!(parse_autoconfig_state(out).unwrap(), false);
    }

    #[test]
    fn parse_enabled_word() {
        assert_eq!(
            parse_autoconfig_state("AutoConfig : Enabled\r\n").unwrap(),
            true
        );
    }

    #[test]
    fn parse_disabled_word() {
        assert_eq!(
            parse_autoconfig_state("AutoConfig : Disabled\r\n").unwrap(),
            false
        );
    }

    #[test]
    fn parse_section_header_skipped() {
        // "Auto configuration settings" has no colon — must not cause a false match
        let out = "Auto configuration settings\r\nAllow auto configuration : Yes\r\n";
        assert_eq!(parse_autoconfig_state(out).unwrap(), true);
    }

    #[test]
    fn parse_sentence_enabled() {
        // Actual Windows 11 format
        let out = "    Auto configuration logic is enabled on interface \"Wi-Fi\"\r\n";
        assert_eq!(parse_autoconfig_state(out).unwrap(), true);
    }

    #[test]
    fn parse_sentence_disabled() {
        let out = "    Auto configuration logic is disabled on interface \"Wi-Fi\"\r\n";
        assert_eq!(parse_autoconfig_state(out).unwrap(), false);
    }

    #[test]
    fn parse_fail_on_unknown() {
        assert!(parse_autoconfig_state("nothing relevant here\r\n").is_err());
    }
}
