# heapless-wildcard

A tiny, allocation-free wildcard pattern matcher for `no_std` Rust.

`heapless-wildcard` matches strings and byte slices using `*`, `?`, and
backslash escapes. It uses no heap allocation, no recursion, and constant extra
space, making it suitable for embedded and bare-metal targets. Worst-case
matching time is O(pattern length × text length).

## Features

- `#![no_std]` with no external dependencies
- Zero heap allocation, no recursion, and O(1) extra space
- Documented O(pattern length × text length) worst-case time
- `*` matches any sequence of zero or more characters/bytes
- `?` matches exactly one character/byte
- `\` escapes the next character or byte
- UTF-8-aware string matching
- Byte-slice matching for binary data
- Reusable `Pattern` and `BytePattern` types
- Optional custom escape character

## Pattern syntax

| Token | Meaning |
| --- | --- |
| `*` | Match any sequence, including an empty sequence |
| `?` | Match exactly one character or byte |
| `\x` | Match `x` literally |
| `\\` | Match a literal backslash |

A trailing backslash is treated as a literal backslash. For string patterns,
`?` matches one Unicode scalar value. For byte patterns, `?` matches one byte.

The escape character always takes precedence. If a custom escape character is
`*` or `?`, that character is no longer available as a wildcard; use a
non-wildcard escape such as the default `\` or `#` if you need both wildcards.

## Usage

```rust
use heapless_wildcard::{Pattern, wildcard_match};

assert!(wildcard_match("*.rs", "src/lib.rs"));
assert!(wildcard_match("a?c", "abc"));
assert!(!wildcard_match("a?c", "ac"));

// Escaped metacharacters match literally.
assert!(wildcard_match(r"a\*c", "a*c"));
assert!(wildcard_match(r"a\?c", "a?c"));
assert!(wildcard_match(r"a\\c", r"a\c"));

// Reuse a pattern view without allocating.
let pattern = Pattern::new("logs/*.log");
assert!(pattern.is_match("logs/app.log"));
assert!(pattern.is_match("logs/2024/app.log"));
assert!(!pattern.is_match("logs/app.txt"));
```

### Custom escape character

```rust
use heapless_wildcard::{Pattern, wildcard_match_with_escape};

assert!(wildcard_match_with_escape("#*", "*", '#'));
assert!(wildcard_match_with_escape("a#?c", "a?c", '#'));

let pattern = Pattern::with_escape("file#*.txt", '#');
assert!(pattern.is_match("file*.txt"));

// An escape character that is itself a wildcard disables that wildcard.
assert!(wildcard_match_with_escape("**", "*", '*'));
assert!(!wildcard_match_with_escape("**", "abc", '*'));
assert!(wildcard_match_with_escape("a?b", "axb", '*'));
assert!(wildcard_match_with_escape("a*b", "axxxb", '?'));
```

### Byte slices

Byte matching is useful for binary protocols and non-UTF-8 data.

```rust
use heapless_wildcard::{
    BytePattern, wildcard_match_bytes, wildcard_match_bytes_with_escape,
};

assert!(wildcard_match_bytes(b"*.rs", b"src/lib.rs"));
assert!(wildcard_match_bytes(b"a?c", b"a\xffc"));
assert!(wildcard_match_bytes(br"a\*c", b"a*c"));

let pattern = BytePattern::new(b"file_?.bin");
assert!(pattern.is_match(b"file_1.bin"));
assert!(!pattern.is_match(b"file_.bin"));

assert!(wildcard_match_bytes_with_escape(b"#*", b"*", b'#'));
```

## API

### Functions

```rust,ignore
pub fn wildcard_match(pattern: &str, text: &str) -> bool;
pub fn wildcard_match_with_escape(pattern: &str, text: &str, escape: char) -> bool;
pub fn wildcard_match_bytes(pattern: &[u8], text: &[u8]) -> bool;
pub fn wildcard_match_bytes_with_escape(
    pattern: &[u8],
    text: &[u8],
    escape: u8,
) -> bool;
```

### Reusable patterns

```rust,ignore
pub struct Pattern<'a> { /* ... */ }

impl<'a> Pattern<'a> {
    pub const fn new(pattern: &'a str) -> Self;
    pub const fn with_escape(pattern: &'a str, escape: char) -> Self;
    pub const fn as_str(&self) -> &'a str;
    pub fn is_match(&self, text: &str) -> bool;
}

pub struct BytePattern<'a> { /* ... */ }

impl<'a> BytePattern<'a> {
    pub const fn new(pattern: &'a [u8]) -> Self;
    pub const fn with_escape(pattern: &'a [u8], escape: u8) -> Self;
    pub const fn as_bytes(&self) -> &'a [u8];
    pub fn is_match(&self, text: &[u8]) -> bool;
}
```

`Pattern` and `BytePattern` are lightweight borrowed wrappers around the pattern
text; they do not compile or cache tokens. Constructing them does not allocate,
but each `is_match` call re-scans the pattern directly.

## Complexity

All matchers are iterative and use O(1) extra space with no heap allocation.
The greedy backtracking algorithm is not linear in the worst case: running time
is O(pattern length × text length), for example with patterns containing many
`*` segments that fail only near the end of a long text. Validate or bound
untrusted patterns and texts on latency-sensitive systems.

## `no_std` support

The crate is always `#![no_std]` and has no dependencies. It can be used
directly in embedded projects:

```rust,ignore
#![no_std]

use heapless_wildcard::wildcard_match;

pub fn is_rust_source(path: &str) -> bool {
    wildcard_match("*.rs", path)
}
```

## License

Licensed under the MIT License. See [LICENSE](LICENSE).
