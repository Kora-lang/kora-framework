//! Declarative Input Validation & Sanitization Library for Kora Backend DTOs.

use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldError {
    pub field: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub errors: Vec<FieldError>,
}

impl ValidationReport {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn into_result(self) -> Result<(), Self> {
        if self.is_valid() { Ok(()) } else { Err(self) }
    }
}

/// Accumulating DTO validator producing structured 422 validation error payloads.
#[derive(Debug, Default)]
pub struct Validator {
    errors: Vec<FieldError>,
}

impl Validator {
    pub fn new() -> Self {
        Self::default()
    }

    fn push(&mut self, field: &str, code: &str, message: impl Into<String>) {
        self.errors.push(FieldError {
            field: field.to_string(),
            code: code.to_string(),
            message: message.into(),
        });
    }

    pub fn required(&mut self, field: &str, value: &str) -> &mut Self {
        if value.trim().is_empty() {
            self.push(field, "required", format!("{field} is required"));
        }
        self
    }

    pub fn length_between(
        &mut self,
        field: &str,
        value: &str,
        min: usize,
        max: usize,
    ) -> &mut Self {
        let len = value.chars().count();
        if len < min || len > max {
            self.push(
                field,
                "length",
                format!("{field} length must be between {min} and {max} characters"),
            );
        }
        self
    }

    pub fn range_i64(&mut self, field: &str, value: i64, min: i64, max: i64) -> &mut Self {
        if value < min || value > max {
            self.push(
                field,
                "range",
                format!("{field} must be between {min} and {max}"),
            );
        }
        self
    }

    pub fn email(&mut self, field: &str, value: &str) -> &mut Self {
        if !is_valid_email(value) {
            self.push(
                field,
                "email",
                format!("{field} must be a valid email address"),
            );
        }
        self
    }

    pub fn http_url(&mut self, field: &str, value: &str, require_https: bool) -> &mut Self {
        if !is_valid_http_url(value, require_https) {
            let expected = if require_https {
                "https://"
            } else {
                "http:// or https://"
            };
            self.push(
                field,
                "url",
                format!("{field} must be a valid {expected} URL"),
            );
        }
        self
    }

    pub fn ip_addr(&mut self, field: &str, value: &str) -> &mut Self {
        if value.parse::<IpAddr>().is_err() {
            self.push(
                field,
                "ip",
                format!("{field} must be a valid IPv4 or IPv6 address"),
            );
        }
        self
    }

    pub fn uuid(&mut self, field: &str, value: &str) -> &mut Self {
        if Uuid::parse_str(value).is_err() {
            self.push(field, "uuid", format!("{field} must be a valid UUID"));
        }
        self
    }

    pub fn e164_phone(&mut self, field: &str, value: &str) -> &mut Self {
        if !is_valid_e164(value) {
            self.push(
                field,
                "phone",
                format!("{field} must be a valid E.164 phone number (e.g. +14155552671)"),
            );
        }
        self
    }

    pub fn iban(&mut self, field: &str, value: &str) -> &mut Self {
        if !is_valid_iban(value) {
            self.push(
                field,
                "iban",
                format!("{field} failed ISO 13616 IBAN checksum"),
            );
        }
        self
    }

    pub fn credit_card_luhn(&mut self, field: &str, value: &str) -> &mut Self {
        if !is_valid_luhn(value) {
            self.push(
                field,
                "luhn",
                format!("{field} failed Luhn check digit validation"),
            );
        }
        self
    }

    pub fn one_of(&mut self, field: &str, value: &str, allowed: &[&str]) -> &mut Self {
        if !allowed.contains(&value) {
            self.push(
                field,
                "enum",
                format!("{field} must be one of: {}", allowed.join(", ")),
            );
        }
        self
    }

    pub fn finish(self) -> ValidationReport {
        ValidationReport {
            errors: self.errors,
        }
    }
}

pub fn is_valid_email(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.len() > 254 || trimmed.contains(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    if local.is_empty()
        || local.len() > 64
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
    {
        return false;
    }
    if domain.len() < 3
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
        || domain.contains('@')
    {
        return false;
    }
    let tld = domain.rsplit('.').next().unwrap_or("");
    tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

pub fn is_valid_http_url(value: &str, require_https: bool) -> bool {
    let trimmed = value.trim();
    if trimmed.contains(char::is_whitespace) {
        return false;
    }
    let rest = if let Some(r) = trimmed.strip_prefix("https://") {
        r
    } else if !require_https {
        let Some(r) = trimmed.strip_prefix("http://") else {
            return false;
        };
        r
    } else {
        return false;
    };
    let authority = rest
        .split('/')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("");
    if authority.contains('@') {
        return false;
    }
    let host_no_port = authority.split(':').next().unwrap_or("");
    !host_no_port.is_empty()
}

pub fn is_valid_e164(value: &str) -> bool {
    let Some(digits) = value.strip_prefix('+') else {
        return false;
    };
    (8..=15).contains(&digits.len())
        && digits.starts_with(|c: char| ('1'..='9').contains(&c))
        && digits.chars().all(|c| c.is_ascii_digit())
}

/// Validates ISO 13616 IBAN structure and Mod-97 checksum.
pub fn is_valid_iban(value: &str) -> bool {
    let clean: String = value
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if !(15..=34).contains(&clean.len()) {
        return false;
    }
    let bytes = clean.as_bytes();
    if !bytes[0].is_ascii_uppercase()
        || !bytes[1].is_ascii_uppercase()
        || !bytes[2].is_ascii_digit()
        || !bytes[3].is_ascii_digit()
    {
        return false;
    }
    let rearranged = format!("{}{}", &clean[4..], &clean[..4]);
    let mut rem: u32 = 0;
    for ch in rearranged.chars() {
        if ch.is_ascii_digit() {
            rem = (rem * 10 + (ch as u32 - '0' as u32)) % 97;
        } else if ch.is_ascii_uppercase() {
            let val = (ch as u32 - 'A' as u32) + 10;
            rem = (rem * 100 + val) % 97;
        } else {
            return false;
        }
    }
    rem == 1
}

/// Validates payment card numbers using the Luhn Mod-10 algorithm.
pub fn is_valid_luhn(value: &str) -> bool {
    let digits: Vec<u32> = value
        .chars()
        .filter(|c| *c != ' ' && *c != '-')
        .map(|c| c.to_digit(10))
        .collect::<Option<Vec<u32>>>()
        .unwrap_or_default();
    if !(12..=19).contains(&digits.len()) {
        return false;
    }
    let mut sum = 0u32;
    let mut double = false;
    for &d in digits.iter().rev() {
        let mut n = d;
        if double {
            n *= 2;
            if n > 9 {
                n -= 9;
            }
        }
        sum += n;
        double = !double;
    }
    sum.is_multiple_of(10)
}

/// Escapes HTML special characters to neutralize reflected/stored XSS vectors.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            other => out.push(other),
        }
    }
    out
}

/// Strips ASCII control characters (except newline and tab) and trims surrounding whitespace.
pub fn sanitize_text(input: &str) -> String {
    input
        .chars()
        .filter(|&c| !c.is_control() || c == '\n' || c == '\t')
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_dto_fields_and_blocks_xss_urls() {
        let mut v = Validator::new();
        v.required("name", "Ahmet")
            .email("email", "ahmet@kora-lang.org")
            .http_url("website", "https://www.kora-lang.org/", true)
            .ip_addr("ip", "192.168.1.10")
            .e164_phone("phone", "+14155552671")
            .iban("iban", "DE89 3704 0044 0532 0130 00")
            .credit_card_luhn("card", "4242-4242-4242-4242")
            .one_of("role", "admin", &["admin", "editor"]);
        assert!(v.finish().is_valid());

        let mut bad = Validator::new();
        bad.http_url("webhook", "javascript:alert(1)", false)
            .email("email", "not-an-email")
            .iban("iban", "DE00 3704 0044 0532 0130 00")
            .credit_card_luhn("card", "4242-4242-4242-4241");
        let report = bad.finish();
        assert_eq!(report.errors.len(), 4);
    }

    #[test]
    fn escapes_html_and_strips_control_chars() {
        assert_eq!(
            escape_html("<script>alert('x')</script>"),
            "&lt;script&gt;alert(&#x27;x&#x27;)&lt;/script&gt;"
        );
        assert_eq!(sanitize_text("  hello\x00world\r\n "), "helloworld");
    }
}
