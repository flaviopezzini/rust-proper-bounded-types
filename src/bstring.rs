//! [`BString<MIN, MAX>`] holds a string whose length, counted in `char`s,
//! is always within `MIN..=MAX`.
//!
//! # Compile-time checks
//!
//! Invalid bounds (`MIN > MAX`) are rejected at compile time as soon as the
//! type is constructed:
//!
//! ```compile_fail
//! use proper_bounded_types::BString;
//! let s = BString::<5, 2>::try_from("abc");
//! ```
//!
//! String literals can be checked at compile time by constructing them with
//! `BString::from_static` in a const context (an inline `const { ... }` block
//! or a `const` item). Outside a const context, `from_static` panics at
//! runtime instead of failing to compile.
//!
//! ```
//! use proper_bounded_types::BString;
//! let ok: BString<1, 100> = const { BString::from_static("hello") };
//! const GREETING: BString<1, 10> = BString::from_static("hi");
//! assert_eq!(ok, "hello");
//! assert_eq!(GREETING, "hi");
//! ```
//!
//! Too long or too short literals fail to compile:
//!
//! ```compile_fail
//! use proper_bounded_types::BString;
//! let overload: BString<1, 2> = const { BString::from_static("abc") };
//! ```
//!
//! ```compile_fail
//! use proper_bounded_types::BString;
//! let empty: BString<1, 2> = const { BString::from_static("") };
//! ```
//!
//! # Runtime checks
//!
//! Strings that are only known at runtime are validated with
//! [`TryFrom`] / [`FromStr`]:
//!
//! ```
//! use proper_bounded_types::{BString, BStringError};
//! let name: BString<1, 5> = "Ada".try_into().unwrap();
//! assert_eq!(name.as_str(), "Ada");
//!
//! let err = BString::<1, 2>::try_from("abc").unwrap_err();
//! assert_eq!(err, BStringError::TooLong { max: 2, actual: 3 });
//! ```

use std::borrow::{Borrow, Cow};
use std::fmt;
use std::ops::Deref;
use std::str::FromStr;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BString<const MIN: usize, const MAX: usize> {
    inner: Cow<'static, str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BStringError {
    TooShort { min: usize, actual: usize },
    TooLong { max: usize, actual: usize },
}

impl fmt::Display for BStringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { min, actual } => {
                write!(f, "string has {actual} chars, minimum is {min}")
            }
            Self::TooLong { max, actual } => {
                write!(f, "string has {actual} chars, maximum is {max}")
            }
        }
    }
}

impl std::error::Error for BStringError {}

const fn utf8_char_width(lead: u8) -> usize {
    match lead {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        _ => 4,
    }
}

const fn char_count(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut count = 0;
    while i < bytes.len() {
        i += utf8_char_width(bytes[i]);
        count += 1;
    }
    count
}

impl<const MIN: usize, const MAX: usize> BString<MIN, MAX> {
    pub const MIN: usize = MIN;
    pub const MAX: usize = MAX;

    const BOUNDS_OK: () = assert!(MIN <= MAX, "BString bounds are invalid: MIN > MAX");

    pub const fn from_static(s: &'static str) -> Self {
        let () = Self::BOUNDS_OK;
        let len = char_count(s);
        assert!(len >= MIN, "string is shorter than BString's MIN");
        assert!(len <= MAX, "string is longer than BString's MAX");
        Self {
            inner: Cow::Borrowed(s),
        }
    }

    fn check(s: &str) -> Result<(), BStringError> {
        let () = Self::BOUNDS_OK;
        let actual = s.chars().count();
        if actual < MIN {
            Err(BStringError::TooShort { min: MIN, actual })
        } else if actual > MAX {
            Err(BStringError::TooLong { max: MAX, actual })
        } else {
            Ok(())
        }
    }

    pub fn as_str(&self) -> &str {
        &self.inner
    }

    pub fn char_len(&self) -> usize {
        self.inner.chars().count()
    }

    pub fn into_string(self) -> String {
        self.inner.into_owned()
    }
}

impl<const MIN: usize, const MAX: usize> TryFrom<&str> for BString<MIN, MAX> {
    type Error = BStringError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::check(s)?;
        Ok(Self {
            inner: Cow::Owned(s.to_owned()),
        })
    }
}

impl<const MIN: usize, const MAX: usize> TryFrom<String> for BString<MIN, MAX> {
    type Error = BStringError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::check(&s)?;
        Ok(Self {
            inner: Cow::Owned(s),
        })
    }
}

impl<const MIN: usize, const MAX: usize> FromStr for BString<MIN, MAX> {
    type Err = BStringError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s)
    }
}

impl<const MIN: usize, const MAX: usize> From<BString<MIN, MAX>> for String {
    fn from(s: BString<MIN, MAX>) -> Self {
        s.into_string()
    }
}

impl<const MIN: usize, const MAX: usize> Deref for BString<MIN, MAX> {
    type Target = str;

    fn deref(&self) -> &str {
        &self.inner
    }
}

impl<const MIN: usize, const MAX: usize> AsRef<str> for BString<MIN, MAX> {
    fn as_ref(&self) -> &str {
        &self.inner
    }
}

impl<const MIN: usize, const MAX: usize> Borrow<str> for BString<MIN, MAX> {
    fn borrow(&self) -> &str {
        &self.inner
    }
}

impl<const MIN: usize, const MAX: usize> fmt::Display for BString<MIN, MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&*self.inner, f)
    }
}

impl<const MIN: usize, const MAX: usize> fmt::Debug for BString<MIN, MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.inner, f)
    }
}

impl<const MIN: usize, const MAX: usize> PartialEq<str> for BString<MIN, MAX> {
    fn eq(&self, other: &str) -> bool {
        *self.inner == *other
    }
}

impl<const MIN: usize, const MAX: usize> PartialEq<&str> for BString<MIN, MAX> {
    fn eq(&self, other: &&str) -> bool {
        *self.inner == **other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn const_construction_within_bounds() {
        let s: BString<1, 100> = const { BString::from_static("hello") };
        assert_eq!(s, "hello");
        assert_eq!(s.char_len(), 5);
    }

    #[test]
    fn exact_bounds_are_inclusive() {
        assert!(BString::<2, 3>::try_from("ab").is_ok());
        assert!(BString::<2, 3>::try_from("abc").is_ok());
    }

    #[test]
    fn too_short() {
        assert_eq!(
            BString::<1, 5>::try_from(""),
            Err(BStringError::TooShort { min: 1, actual: 0 })
        );
    }

    #[test]
    fn too_long() {
        assert_eq!(
            BString::<1, 2>::try_from(String::from("abc")),
            Err(BStringError::TooLong { max: 2, actual: 3 })
        );
    }

    #[test]
    fn counts_chars_not_bytes() {
        let s: BString<5, 5> = "héllo".parse().unwrap();
        assert_eq!(s.len(), 6);
        assert_eq!(s.char_len(), 5);
        let c: BString<5, 5> = const { BString::from_static("héllo") };
        assert_eq!(c, s);
    }

    #[test]
    fn const_char_count_matches_std() {
        for s in [
            "",
            "a",
            "héllo",
            "日本語",
            "🦀🦀",
            "a\u{0301}",
            "ß€𝄞x",
            "\u{7F}\u{80}\u{7FF}\u{800}\u{FFFF}\u{10000}\u{10FFFF}",
        ] {
            assert_eq!(char_count(s), s.chars().count(), "{s:?}");
        }
    }

    #[test]
    #[should_panic(expected = "longer than BString's MAX")]
    fn from_static_at_runtime_panics() {
        let _ = BString::<1, 2>::from_static("abc");
    }
}
