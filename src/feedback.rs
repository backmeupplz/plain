//! `plain feedback`: opens the mail app with an email to plain's developer already written, the same email Plaintext's
//! *Send feedback…* writes. The details are only the version, the system, the computer's model and CPU and the
//! language: never a path, a network, an address, a key or anything from the project.

pub const SUPPORT: &str = "support@borodutch.com";

pub struct Feedback {
    /// `mailto:` with the subject and body, percent-encoded.
    pub url: String,
    /// For when nothing opens the link: the address, the subject and the details, to paste into any email.
    pub text: String,
}

pub fn email(version: &str, os: &str, device: &str, language: &str) -> Feedback {
    let subject = format!("plain feedback (CLI {version})");
    let details: String = [("App", format!("plain CLI {version}")), ("System", os.into()), ("Device", device.into()), ("Language", language.into())]
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("{k}: {v}\n"))
        .collect();
    // two empty lines to write in, then the details below a `--`
    let body = format!("\n\n--\n{details}");
    let url = format!("mailto:{SUPPORT}?subject={}&body={}", encode(&subject), encode(&body.replace('\n', "\r\n")));
    Feedback { url, text: format!("To: {SUPPORT}\nSubject: {subject}\n\n{details}") }
}

/// Percent-encodes all but RFC 3986's unreserved characters, as `encodeURIComponent` does and `mailto:` needs.
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let o = std::process::Command::new(cmd).args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

pub fn run() {
    let os = match std::env::consts::OS {
        "macos" => output("/usr/bin/sw_vers", &["-productVersion"]).map_or("macOS".into(), |v| format!("macOS {v}")),
        "linux" => std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|r| r.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).map(|v| v.trim_matches(['"', '\'']).to_string()))
            .unwrap_or_else(|| "Linux".into()),
        os => os.into(),
    };
    // en_US.UTF-8 → en-US
    let language = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .map(|v| v.split(['.', '@']).next().unwrap_or("").replace('_', "-"))
        .find(|l| !l.is_empty() && l != "C" && l != "POSIX")
        // macOS terminals don't always set LANG; the system's region (en_US, de_DE@rg=…) is the same thing
        .or_else(|| output("/usr/bin/defaults", &["read", "-g", "AppleLocale"]).map(|v| v.split('@').next().unwrap_or("").replace('_', "-")))
        .unwrap_or_default();
    // the hardware model as the system gives it to anyone (MacBookPro18,4, the firmware's product name), else the CPU
    let model = match std::env::consts::OS {
        "macos" => output("/usr/sbin/sysctl", &["-n", "hw.model"]),
        "linux" => std::fs::read_to_string("/sys/class/dmi/id/product_name").ok().map(|m| m.trim().to_string()).filter(|m| !m.is_empty()),
        _ => None,
    };
    let device = model.map_or(std::env::consts::ARCH.to_string(), |m| format!("{m} ({})", std::env::consts::ARCH));
    let f = email(env!("CARGO_PKG_VERSION"), &os, &device, &language);
    // By name from PATH, keeping the terminal: with no mail app, xdg-open may hand the link to a text browser that asks there.
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    if std::process::Command::new(opener).arg(&f.url).status().is_ok_and(|s| s.success()) {
        println!("Opened your mail app with an email to plain's developer. Write above the line and send it.");
    } else {
        println!("No mail app opened. Send your feedback to this address, with these details below it:\n\n{}\n{}", f.text, f.url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_email() {
        let f = email("0.6.0", "macOS 26.1", "MacBookPro18,4 (aarch64)", "en-US");
        assert_eq!(
            f.url,
            "mailto:support@borodutch.com?subject=plain%20feedback%20%28CLI%200.6.0%29&body=%0D%0A%0D%0A--%0D%0AApp%3A%20plain%20CLI%200.6.0%0D%0ASystem%3A%20macOS%2026.1%0D%0ADevice%3A%20MacBookPro18%2C4%20%28aarch64%29%0D%0ALanguage%3A%20en-US%0D%0A"
        );
        assert_eq!(f.text, "To: support@borodutch.com\nSubject: plain feedback (CLI 0.6.0)\n\nApp: plain CLI 0.6.0\nSystem: macOS 26.1\nDevice: MacBookPro18,4 (aarch64)\nLanguage: en-US\n");
        // an unknown language is left out
        assert_eq!(email("0.6.0", "Ubuntu 24.04 LTS", "x86_64", "").text.lines().last(), Some("Device: x86_64"));
    }
}
