use super::process;
use std::{
    process::Command,
    time::{Duration, Instant},
};

const MAX_TEXT: u64 = 1024 * 1024;

pub(in crate::core::omni) struct Recognizer<'a> {
    languages: &'a str,
    pub(in crate::core::omni) deadline: Instant,
}

impl<'a> Recognizer<'a> {
    pub(in crate::core::omni) fn new(languages: &'a str) -> Result<Self, String> {
        if languages.len() > 128
            || !languages.split('+').all(|code| {
                !code.is_empty() && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
        {
            return Err("invalid OCR languages; use codes like eng+fra".to_owned());
        }
        let deadline = Instant::now() + Duration::from_secs(180);
        check_languages(languages, deadline)?;
        Ok(Self {
            languages,
            deadline,
        })
    }

    pub(in crate::core::omni) fn image(&self, image: &[u8]) -> Result<String, String> {
        let output = process::run(
            "tesseract",
            Command::new("tesseract")
                .args(["stdin", "stdout", "-l", self.languages])
                .env("OMP_THREAD_LIMIT", "1"),
            image,
            MAX_TEXT,
            self.deadline,
        )?;
        String::from_utf8(output).map_err(|e| format!("invalid OCR text: {e}"))
    }
}

fn check_languages(languages: &str, deadline: Instant) -> Result<(), String> {
    let output = process::run(
        "tesseract",
        Command::new("tesseract").arg("--list-langs"),
        &[],
        MAX_TEXT,
        deadline,
    )?;
    let names = String::from_utf8(output).map_err(|e| e.to_string())?;
    for code in languages.split('+') {
        if !names.lines().skip(1).any(|name| name.trim() == code) {
            return Err(format!("Tesseract language data not installed: {code}"));
        }
    }
    Ok(())
}
