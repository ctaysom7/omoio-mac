//! The text on the Mac's clipboard.

pub fn text() -> Option<String> {
    let out = std::process::Command::new("/usr/bin/pbpaste").env("LC_CTYPE", "UTF-8").output().ok()?;
    out.status.success().then(|| String::from_utf8(out.stdout).ok()).flatten().filter(|text| !text.is_empty())
}
