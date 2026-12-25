#![doc = include_str!("../README.md")]
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StrToken {
    Star,
    Any,
    Literal(char),
}

#[inline]
fn next_str_token(pattern: &str, index: usize, escape: char) -> (StrToken, usize) {
    let ch = pattern[index..]
        .chars()
        .next()
        .expect("index must be within pattern");
    let next_index = index + ch.len_utf8();

    if ch == escape {
        match pattern[next_index..].chars().next() {
            Some(escaped) => (StrToken::Literal(escaped), next_index + escaped.len_utf8()),
            // A trailing escape character matches itself.
            None => (StrToken::Literal(escape), next_index),
        }
    } else if ch == '*' {
        (StrToken::Star, next_index)
    } else if ch == '?' {
        (StrToken::Any, next_index)
    } else {
        (StrToken::Literal(ch), next_index)
    }
}

/// Matches `text` against `pattern` using `*`, `?`, and `escape`.
///
/// `escape` escapes the following character. If it is the last character in
/// the pattern, it matches itself. `?` matches one Unicode scalar value.
///
/// If `escape` is `*` or `?`, that character is treated only as the escape
/// character and is not available as a wildcard.
///
/// Matching uses O(1) extra space. Worst-case running time is O(pattern length
/// × text length).
#[must_use]
pub fn wildcard_match_with_escape(pattern: &str, text: &str, escape: char) -> bool {
    let mut pattern_index = 0;
    let mut text_index = 0;

    // Pattern index immediately after the most recent unescaped `*`, and the
    // text index from which that `*` started consuming.
    let mut star_pattern_index = None;
    let mut star_text_index = 0;

    loop {
        if pattern_index < pattern.len() {
            let (token, next_pattern_index) = next_str_token(pattern, pattern_index, escape);

            match token {
                StrToken::Star => {
                    star_pattern_index = Some(next_pattern_index);
                    star_text_index = text_index;
                    pattern_index = next_pattern_index;
                    continue;
                }
                StrToken::Any if text_index < text.len() => {
                    let ch = text[text_index..]
                        .chars()
                        .next()
                        .expect("text_index must be a character boundary");
                    text_index += ch.len_utf8();
                    pattern_index = next_pattern_index;
                    continue;
                }
                StrToken::Literal(expected) if text_index < text.len() => {
                    let ch = text[text_index..]
                        .chars()
                        .next()
                        .expect("text_index must be a character boundary");
                    if ch == expected {
                        text_index += ch.len_utf8();
                        pattern_index = next_pattern_index;
                        continue;
                    }
                }
                _ => {}
            }
        } else if text_index == text.len() {
            return true;
        }

        // The current token did not match (or the pattern ended while text
        // remained). Let the most recent `*` consume one more character.
        match star_pattern_index {
            Some(next_pattern_index) if star_text_index < text.len() => {
                let ch = text[star_text_index..]
                    .chars()
                    .next()
                    .expect("star_text_index must be a character boundary");
                star_text_index += ch.len_utf8();
                text_index = star_text_index;
                pattern_index = next_pattern_index;
            }
            _ => return false,
        }
    }
}

/// Matches `text` against `pattern`, using `*`, `?`, and `\` as the escape
/// character.
///
/// Matching uses O(1) extra space. Worst-case running time is O(pattern length
/// × text length).
#[must_use]
pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    wildcard_match_with_escape(pattern, text, '\\')
}

#[inline]
fn next_byte_token(pattern: &[u8], index: usize, escape: u8) -> (u8, bool, usize) {
    // Returns (byte, is_wildcard, next_index). Wildcards are `*`/`?` and are
    // only returned by the caller when `is_wildcard` is set.
    let byte = pattern[index];
    if byte == escape {
        if index + 1 < pattern.len() {
            (pattern[index + 1], false, index + 2)
        } else {
            (escape, false, index + 1)
        }
    } else if byte == b'*' {
        (b'*', true, index + 1)
    } else if byte == b'?' {
        (b'?', true, index + 1)
    } else {
        (byte, false, index + 1)
    }
}

/// Matches byte slice `text` against byte slice `pattern` using `*`, `?`,
/// and `escape`.
///
/// `escape` escapes the following byte. If it is the last byte in the
/// pattern, it matches itself. `?` matches one byte.
///
/// If `escape` is `b'*'` or `b'?'`, that byte is treated only as the escape
/// byte and is not available as a wildcard.
///
/// Matching uses O(1) extra space. Worst-case running time is O(pattern length
/// × text length).
#[must_use]
pub fn wildcard_match_bytes_with_escape(pattern: &[u8], text: &[u8], escape: u8) -> bool {
    let mut pattern_index = 0;
    let mut text_index = 0;
    let mut star_pattern_index = None;
    let mut star_text_index = 0;

    loop {
        if pattern_index < pattern.len() {
            let (byte, is_wildcard, next_pattern_index) =
                next_byte_token(pattern, pattern_index, escape);

            if is_wildcard && byte == b'*' {
                star_pattern_index = Some(next_pattern_index);
                star_text_index = text_index;
                pattern_index = next_pattern_index;
                continue;
            } else if is_wildcard && byte == b'?' {
                if text_index < text.len() {
                    text_index += 1;
                    pattern_index = next_pattern_index;
                    continue;
                }
            } else if text_index < text.len() && text[text_index] == byte {
                text_index += 1;
                pattern_index = next_pattern_index;
                continue;
            }
        } else if text_index == text.len() {
            return true;
        }

        match star_pattern_index {
            Some(next_pattern_index) if star_text_index < text.len() => {
                star_text_index += 1;
                text_index = star_text_index;
                pattern_index = next_pattern_index;
            }
            _ => return false,
        }
    }
}

/// Matches byte slice `text` against byte slice `pattern`, using `*`, `?`,
/// and `\` as the escape byte.
///
/// Matching uses O(1) extra space. Worst-case running time is O(pattern length
/// × text length).
#[must_use]
pub fn wildcard_match_bytes(pattern: &[u8], text: &[u8]) -> bool {
    wildcard_match_bytes_with_escape(pattern, text, b'\\')
}

/// A reusable, heapless wildcard pattern backed by a string slice.
///
/// The pattern is not compiled or cached; each call to [`Self::is_match`]
/// scans it directly.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pattern<'a> {
    pattern: &'a str,
    escape: char,
}

impl<'a> Pattern<'a> {
    /// Creates a pattern with `\` as its escape character.
    #[inline]
    pub const fn new(pattern: &'a str) -> Self {
        Self {
            pattern,
            escape: '\\',
        }
    }

    /// Creates a pattern with a custom escape character.
    ///
    /// If `escape` is `*` or `?`, that character is treated only as the escape
    /// character and is not available as a wildcard.
    #[inline]
    pub const fn with_escape(pattern: &'a str, escape: char) -> Self {
        Self { pattern, escape }
    }

    /// Returns the pattern string.
    #[inline]
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.pattern
    }

    /// Returns whether `text` matches this pattern.
    #[inline]
    #[must_use]
    pub fn is_match(&self, text: &str) -> bool {
        wildcard_match_with_escape(self.pattern, text, self.escape)
    }
}

/// A reusable, heapless wildcard pattern backed by a byte slice.
///
/// The pattern is not compiled or cached; each call to [`Self::is_match`]
/// scans it directly.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BytePattern<'a> {
    pattern: &'a [u8],
    escape: u8,
}

impl<'a> BytePattern<'a> {
    /// Creates a byte pattern with `\` as its escape byte.
    #[inline]
    pub const fn new(pattern: &'a [u8]) -> Self {
        Self {
            pattern,
            escape: b'\\',
        }
    }

    /// Creates a byte pattern with a custom escape byte.
    ///
    /// If `escape` is `b'*'` or `b'?'`, that byte is treated only as the escape
    /// byte and is not available as a wildcard.
    #[inline]
    pub const fn with_escape(pattern: &'a [u8], escape: u8) -> Self {
        Self { pattern, escape }
    }

    /// Returns the pattern bytes.
    #[inline]
    #[must_use]
    pub const fn as_bytes(&self) -> &'a [u8] {
        self.pattern
    }

    /// Returns whether `text` matches this pattern.
    #[inline]
    #[must_use]
    pub fn is_match(&self, text: &[u8]) -> bool {
        wildcard_match_bytes_with_escape(self.pattern, text, self.escape)
    }
}
