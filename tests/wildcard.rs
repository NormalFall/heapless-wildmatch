use heapless_wildcard::{
    BytePattern, Pattern, wildcard_match, wildcard_match_bytes, wildcard_match_bytes_with_escape,
    wildcard_match_with_escape,
};

#[test]
fn literals_and_empty_patterns() {
    assert!(wildcard_match("", ""));
    assert!(!wildcard_match("", "a"));
    assert!(!wildcard_match("a", ""));
    assert!(wildcard_match("hello", "hello"));
    assert!(!wildcard_match("hello", "hell"));
    assert!(!wildcard_match("hello", "helloo"));
    assert!(!wildcard_match("hello", "Hello"));
}

#[test]
fn star_matches_any_sequence() {
    assert!(wildcard_match("*", ""));
    assert!(wildcard_match("*", "abc"));
    assert!(wildcard_match("*", "a\nb"));
    assert!(wildcard_match("a*", "a"));
    assert!(wildcard_match("a*", "abc"));
    assert!(wildcard_match("*c", "abc"));
    assert!(wildcard_match("a*c", "abc"));
    assert!(wildcard_match("a*c", "ac"));
    assert!(wildcard_match("a*c", "aXXc"));
    assert!(wildcard_match("*.rs", "src/lib.rs"));
    assert!(!wildcard_match("a*c", "ab"));
    assert!(!wildcard_match("*.rs", "src/lib.py"));
    assert!(wildcard_match("**", "anything"));
    assert!(wildcard_match("a**b", "ab"));
}

#[test]
fn question_matches_exactly_one_character() {
    assert!(wildcard_match("?", "a"));
    assert!(wildcard_match("?", "é"));
    assert!(!wildcard_match("?", ""));
    assert!(!wildcard_match("?", "ab"));
    assert!(wildcard_match("a?c", "abc"));
    assert!(!wildcard_match("a?c", "ac"));
    assert!(wildcard_match("???", "xyz"));
    assert!(!wildcard_match("???", "xy"));
    assert!(wildcard_match("?*?", "a…z"));
    assert!(wildcard_match("file_???.txt", "file_123.txt"));
    assert!(!wildcard_match("file_???.txt", "file_12.txt"));
    assert!(!wildcard_match("file_???.txt", "file_1234.txt"));
}

#[test]
fn escaping_metacharacters() {
    assert!(wildcard_match(r"\*", "*"));
    assert!(!wildcard_match(r"\*", "abc"));
    assert!(wildcard_match(r"\?", "?"));
    assert!(!wildcard_match(r"\?", "a"));
    assert!(wildcard_match(r"\\", r"\"));
    assert!(!wildcard_match(r"\\", "/"));
    assert!(wildcard_match(r"a\*c", "a*c"));
    assert!(!wildcard_match(r"a\*c", "abc"));
    assert!(wildcard_match(r"a\?c", "a?c"));
    assert!(!wildcard_match(r"a\?c", "abc"));
    assert!(wildcard_match(r"a\*", "a*"));
    assert!(!wildcard_match(r"a\*", "abc"));
}

#[test]
fn escaping_other_characters_and_trailing_escape() {
    assert!(wildcard_match(r"\a", "a"));
    assert!(!wildcard_match(r"\a", r"\a"));
    assert!(wildcard_match(r"a\bc", "abc"));
    assert!(wildcard_match(r"trailing\", r"trailing\"));
    assert!(!wildcard_match(r"trailing\", "trailing"));
}

#[test]
fn escapes_work_with_wildcards() {
    assert!(wildcard_match(r"\**", "*abc"));
    assert!(!wildcard_match(r"\**", "abc"));
    assert!(wildcard_match(r"*\\", r"abc\"));
    assert!(wildcard_match(r"*\?", "abc?"));
    assert!(!wildcard_match(r"*\?", "abc"));
    assert!(wildcard_match(r"\*\?", "*?"));
    assert!(wildcard_match(r"*\*", "abc*"));
    assert!(!wildcard_match(r"*\*", "abc"));
    assert!(wildcard_match(r"a\**", "a*rest"));
    assert!(!wildcard_match(r"a\**", "arest"));
    assert!(wildcard_match(r"\*?", "*a"));
    assert!(wildcard_match(r"\*\*", "**"));
}

#[test]
fn unicode_text_and_patterns() {
    assert!(wildcard_match("hé*", "héllo"));
    assert!(wildcard_match("?é?", "aéb"));
    assert!(wildcard_match("*é*", "café"));
    assert!(wildcard_match("日本*", "日本語"));
    assert!(wildcard_match("?", "日"));
    assert!(wildcard_match("?", "🦀"));
    assert!(!wildcard_match("?", "🦀a"));
    assert!(!wildcard_match("?", "🦀🦀"));
    assert!(wildcard_match("caf?", "café"));
    assert!(wildcard_match("*🦀*", "rust 🦀 no_std"));
    assert!(wildcard_match(r"\*é?", "*é!"));
    assert!(wildcard_match(r"\*🦀?", "*🦀!"));
    assert!(wildcard_match("*é", "abcé"));
    assert!(!wildcard_match("*é", "abc"));
    assert!(wildcard_match("*é*é", "éxé"));
    assert!(wildcard_match("*🦀*🦀", "🦀a🦀"));
}

#[test]
fn complex_backtracking_cases() {
    assert!(wildcard_match("*a*b*c*", "xxaxxbxxcxx"));
    assert!(!wildcard_match("*a*b*c*", "xxaxxbxx"));
    assert!(wildcard_match("a*b*c*d", "a___b__c___d"));
    assert!(wildcard_match("*?*?*", "ab"));
    assert!(!wildcard_match("*?*?*", "a"));
    assert!(wildcard_match("***a***b***", "xxxxaxxxxbxxxx"));
    assert!(!wildcard_match("***a***b***c", "xxxxaxxxxbxxxx"));
    assert!(wildcard_match("*\\*a", "xyz*a"));
    assert!(wildcard_match("*a*a*a*a*b", "aaaaaaaaaaaaab"));
    assert!(!wildcard_match("*a*a*a*a*b", "aaaaaaaaaaaaa"));
}

#[test]
fn custom_escape_character() {
    assert!(wildcard_match_with_escape("#*", "*", '#'));
    assert!(wildcard_match_with_escape("##", "#", '#'));
    assert!(wildcard_match_with_escape(r"\*", r"\anything", '#'));
    assert!(wildcard_match_with_escape("a#?", "a?", '#'));
    assert!(wildcard_match_with_escape("a?c", "abc", '#'));
    assert!(Pattern::with_escape("#?", '#').is_match("?"));
    assert!(!Pattern::with_escape("#?", '#').is_match("a"));

    // A wildcard used as the escape character is no longer a wildcard.
    assert!(wildcard_match_with_escape("**", "*", '*'));
    assert!(!wildcard_match_with_escape("**", "abc", '*'));
    assert!(wildcard_match_with_escape("a*b", "ab", '*'));
    assert!(!wildcard_match_with_escape("a*b", "axb", '*'));
    assert!(wildcard_match_with_escape("a?b", "axb", '*'));
    assert!(wildcard_match_with_escape("a*b", "axxxb", '?'));
    assert!(wildcard_match_with_escape("a?b", "ab", '?'));
    assert!(!wildcard_match_with_escape("a?b", "axb", '?'));

    // Multibyte custom escape characters are supported.
    assert!(wildcard_match_with_escape("é*", "*", 'é'));
    assert!(wildcard_match_with_escape("éé", "é", 'é'));
    assert!(wildcard_match_with_escape("aé?", "a?", 'é'));
    assert!(!wildcard_match_with_escape("aé?", "ab", 'é'));
    assert!(Pattern::with_escape("é?", 'é').is_match("?"));
}

#[test]
fn reusable_patterns() {
    let pattern = Pattern::new("src/*.rs");
    assert!(pattern.is_match("src/lib.rs"));
    assert!(pattern.is_match("src/main.rs"));
    assert!(!pattern.is_match("tests/lib.rs"));
    assert_eq!(pattern.as_str(), "src/*.rs");

    let longer = Pattern::new("logs/*.log");
    assert_eq!(longer.as_str(), "logs/*.log");
    assert!(longer.is_match("logs/app.log"));
    assert!(longer.is_match("logs/2024/12/app.log"));
    assert!(!longer.is_match("logs/app.txt"));

    let copy = longer;
    assert_eq!(copy, longer);
}

#[test]
fn byte_matching() {
    assert!(wildcard_match_bytes(b"", b""));
    assert!(wildcard_match_bytes(b"*", b""));
    assert!(wildcard_match_bytes(b"*", b"anything"));
    assert!(wildcard_match_bytes(b"*.rs", b"src/lib.rs"));
    assert!(wildcard_match_bytes(b"a?c", b"abc"));
    assert!(wildcard_match_bytes(b"a?c", b"a\xffc"));
    assert!(wildcard_match_bytes(b"??", b"\x00\xff"));
    assert!(!wildcard_match_bytes(b"?", b"\x00\xff"));
    assert!(wildcard_match_bytes(br"a\*c", b"a*c"));
    assert!(!wildcard_match_bytes(br"a\*c", b"abc"));
    assert!(wildcard_match_bytes(br"a\\c", br"a\c"));
    assert!(!wildcard_match_bytes(b"?", b""));

    let pattern = BytePattern::new(b"file_?.bin");
    assert!(pattern.is_match(b"file_1.bin"));
    assert!(pattern.is_match(b"file_x.bin"));
    assert!(!pattern.is_match(b"file_.bin"));
    assert_eq!(pattern.as_bytes(), b"file_?.bin");
    assert!(BytePattern::with_escape(b"#*", b'#').is_match(b"*"));
}

#[test]
fn byte_question_matches_one_byte() {
    assert!(wildcard_match_bytes(b"?", b"\xff"));
    assert!(wildcard_match_bytes(b"??", "é".as_bytes()));
    assert!(!wildcard_match_bytes(b"?", "é".as_bytes()));
    assert!(wildcard_match_bytes_with_escape(b"#*", b"*", b'#'));
    assert!(wildcard_match_bytes_with_escape(b"a#?", b"a?", b'#'));

    // A wildcard used as the escape byte is no longer a wildcard.
    assert!(wildcard_match_bytes_with_escape(b"**", b"*", b'*'));
    assert!(!wildcard_match_bytes_with_escape(b"**", b"abc", b'*'));
    assert!(wildcard_match_bytes_with_escape(b"a?b", b"axb", b'*'));
    assert!(wildcard_match_bytes_with_escape(b"a*b", b"axxxb", b'?'));
    assert!(wildcard_match_bytes_with_escape(b"a?b", b"ab", b'?'));
    assert!(!wildcard_match_bytes_with_escape(b"a?b", b"axb", b'?'));
}

#[test]
fn long_inputs_do_not_require_heap_or_recursion() {
    let text = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    assert!(wildcard_match("*a*a*a*a*a*a*b", &std::format!("{text}b")));
    assert!(!wildcard_match("*a*a*a*a*a*a*b", text));

    let pattern = "*a*a*a*a*a*a*z";
    let long_text = std::format!("{text}z");
    assert!(wildcard_match(pattern, &long_text));
}

#[test]
fn larger_adversarial_inputs_finish_without_recursion() {
    let text = "a".repeat(4096);
    let suffix = "a".repeat(32);
    let pattern = std::format!("*{suffix}b");
    assert!(!wildcard_match(&pattern, &text));
    assert!(wildcard_match(&pattern, &std::format!("{text}b")));

    let text_bytes = vec![b'a'; 4096];
    let mut pattern_bytes = vec![b'*'];
    pattern_bytes.extend(std::iter::repeat_n(b'a', 32));
    pattern_bytes.push(b'b');
    assert!(!wildcard_match_bytes(&pattern_bytes, &text_bytes));
    let mut matching_bytes = text_bytes.clone();
    matching_bytes.push(b'b');
    assert!(wildcard_match_bytes(&pattern_bytes, &matching_bytes));
}

#[test]
fn string_and_byte_matchers_agree_for_ascii() {
    let patterns = ["", "*", "a?c", r"a\*c", "*a*b", r"\**", "??", r"a*b\"];
    let texts = ["", "a", "abc", "a*c", "xxaxxbxx", "*abc", "a\\", "ab"];

    for pattern in patterns {
        for text in texts {
            assert_eq!(
                wildcard_match(pattern, text),
                wildcard_match_bytes(pattern.as_bytes(), text.as_bytes()),
                "pattern={pattern:?} text={text:?}"
            );
        }
    }
}

#[derive(Clone, Copy)]
enum RefToken<T> {
    Star,
    Any,
    Literal(T),
}

fn reference_string_match(pattern: &str, text: &str, escape: char) -> bool {
    let mut tokens = Vec::new();
    let mut pattern_chars = pattern.chars();
    while let Some(ch) = pattern_chars.next() {
        if ch == escape {
            tokens.push(RefToken::Literal(pattern_chars.next().unwrap_or(escape)));
        } else if ch == '*' {
            tokens.push(RefToken::Star);
        } else if ch == '?' {
            tokens.push(RefToken::Any);
        } else {
            tokens.push(RefToken::Literal(ch));
        }
    }

    let text: Vec<char> = text.chars().collect();
    let mut dp = vec![vec![false; text.len() + 1]; tokens.len() + 1];
    dp[tokens.len()][text.len()] = true;

    for pi in (0..tokens.len()).rev() {
        for ti in (0..=text.len()).rev() {
            dp[pi][ti] = match tokens[pi] {
                RefToken::Star => dp[pi + 1][ti] || (ti < text.len() && dp[pi][ti + 1]),
                RefToken::Any => ti < text.len() && dp[pi + 1][ti + 1],
                RefToken::Literal(expected) => {
                    ti < text.len() && text[ti] == expected && dp[pi + 1][ti + 1]
                }
            };
        }
    }

    dp[0][0]
}

fn reference_byte_match(pattern: &[u8], text: &[u8], escape: u8) -> bool {
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < pattern.len() {
        let byte = pattern[index];
        index += 1;
        if byte == escape {
            if index < pattern.len() {
                tokens.push(RefToken::Literal(pattern[index]));
                index += 1;
            } else {
                tokens.push(RefToken::Literal(escape));
            }
        } else if byte == b'*' {
            tokens.push(RefToken::Star);
        } else if byte == b'?' {
            tokens.push(RefToken::Any);
        } else {
            tokens.push(RefToken::Literal(byte));
        }
    }

    let mut dp = vec![vec![false; text.len() + 1]; tokens.len() + 1];
    dp[tokens.len()][text.len()] = true;

    for pi in (0..tokens.len()).rev() {
        for ti in (0..=text.len()).rev() {
            dp[pi][ti] = match tokens[pi] {
                RefToken::Star => dp[pi + 1][ti] || (ti < text.len() && dp[pi][ti + 1]),
                RefToken::Any => ti < text.len() && dp[pi + 1][ti + 1],
                RefToken::Literal(expected) => {
                    ti < text.len() && text[ti] == expected && dp[pi + 1][ti + 1]
                }
            };
        }
    }

    dp[0][0]
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 32
    }

    fn index(&mut self, len: usize) -> usize {
        (self.next() as usize) % len
    }
}

#[test]
fn differential_string_matching() {
    let pattern_chars = ['a', 'b', '*', '?', '\\', '#', 'é', '🦀'];
    let text_chars = ['a', 'b', '*', '?', '\\', '#', 'é', '🦀', 'x'];
    let escapes = ['\\', '#', '*', '?', 'é'];
    let mut rng = Lcg(0x1234_5678_9abc_def0);

    for escape in escapes {
        for _ in 0..2000 {
            let pattern_len = rng.index(8);
            let text_len = rng.index(8);
            let mut pattern = String::new();
            for _ in 0..pattern_len {
                pattern.push(pattern_chars[rng.index(pattern_chars.len())]);
            }
            let mut text = String::new();
            for _ in 0..text_len {
                text.push(text_chars[rng.index(text_chars.len())]);
            }

            let actual = wildcard_match_with_escape(&pattern, &text, escape);
            let expected = reference_string_match(&pattern, &text, escape);
            assert_eq!(
                actual, expected,
                "pattern={pattern:?} text={text:?} escape={escape:?}"
            );
        }
    }
}

#[test]
fn differential_byte_matching() {
    let pattern_bytes = [b'a', b'b', b'*', b'?', b'\\', b'#', 0x00, 0xff];
    let text_bytes = [b'a', b'b', b'*', b'?', b'\\', b'#', 0x00, 0xff, b'x'];
    let escapes = [b'\\', b'#', b'*', b'?', 0xff];
    let mut rng = Lcg(0xfedc_ba98_7654_3210);

    for escape in escapes {
        for _ in 0..2000 {
            let pattern_len = rng.index(8);
            let text_len = rng.index(8);
            let pattern: Vec<u8> = (0..pattern_len)
                .map(|_| pattern_bytes[rng.index(pattern_bytes.len())])
                .collect();
            let text: Vec<u8> = (0..text_len)
                .map(|_| text_bytes[rng.index(text_bytes.len())])
                .collect();

            let actual = wildcard_match_bytes_with_escape(&pattern, &text, escape);
            let expected = reference_byte_match(&pattern, &text, escape);
            assert_eq!(
                actual, expected,
                "pattern={pattern:?} text={text:?} escape={escape:#x}"
            );
        }
    }
}
