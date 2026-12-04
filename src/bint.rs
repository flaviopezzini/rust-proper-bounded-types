//! Bounded integers, one type per primitive integer type:
//!
//! | Type | Inner | | Type | Inner |
//! |------|-------|-|------|-------|
//! | [`BI8`] | `i8` | | [`BU8`] | `u8` |
//! | [`BI16`] | `i16` | | [`BU16`] | `u16` |
//! | [`BI32`] | `i32` | | [`BU32`] | `u32` |
//! | [`BI64`] | `i64` | | [`BU64`] | `u64` |
//! | [`BI128`] | `i128` | | [`BU128`] | `u128` |
//! | [`BIsize`] | `isize` | | [`BUsize`] | `usize` |
//!
//! Each holds a value that is always within `MIN..=MAX`, where `MIN` and
//! `MAX` have the same type as the inner value.
//!
//! # Compile-time checks
//!
//! Invalid bounds (`MIN > MAX`) are rejected at compile time as soon as the
//! type is constructed:
//!
//! ```compile_fail
//! use proper_bounded_types::BI32;
//! let n = BI32::<5, 2>::try_from(3);
//! ```
//!
//! Constant values can be checked at compile time by constructing them with
//! `from_const` in a const context (an inline `const { ... }` block or a
//! `const` item). Outside a const context, `from_const` panics at runtime
//! instead of failing to compile.
//!
//! ```
//! use proper_bounded_types::{BI32, BU16};
//! let percent: BI32<0, 100> = const { BI32::from_const(42) };
//! const DEFAULT_PORT: BU16<1, 65535> = BU16::from_const(8080);
//! assert_eq!(percent, 42);
//! assert_eq!(DEFAULT_PORT.get(), 8080);
//! ```
//!
//! Too small or too large constants fail to compile:
//!
//! ```compile_fail
//! use proper_bounded_types::BI32;
//! let percent: BI32<0, 100> = const { BI32::from_const(101) };
//! ```
//!
//! ```compile_fail
//! use proper_bounded_types::BI32;
//! let percent: BI32<0, 100> = const { BI32::from_const(-1) };
//! ```
//!
//! # Runtime checks
//!
//! Values that are only known at runtime are validated with
//! [`TryFrom`] / [`FromStr`]:
//!
//! ```
//! use proper_bounded_types::{BI32, BIntError, BU8};
//! let age: BU8<0, 150> = 37.try_into().unwrap();
//! assert_eq!(age.get(), 37);
//!
//! let parsed: BI32<-10, 10> = "-7".parse().unwrap();
//! assert_eq!(parsed, -7);
//!
//! let err = BI32::<0, 100>::try_from(250).unwrap_err();
//! assert_eq!(err, BIntError::TooLarge { max: 100, actual: 250 });
//! ```

use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BIntError<T> {
    TooSmall { min: T, actual: T },
    TooLarge { max: T, actual: T },
    Parse(ParseIntError),
}

impl<T: fmt::Display> fmt::Display for BIntError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooSmall { min, actual } => write!(f, "value {actual} is below minimum {min}"),
            Self::TooLarge { max, actual } => write!(f, "value {actual} is above maximum {max}"),
            Self::Parse(e) => write!(f, "invalid integer: {e}"),
        }
    }
}

impl<T: fmt::Debug + fmt::Display> std::error::Error for BIntError<T> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(e) => Some(e),
            _ => None,
        }
    }
}

impl<T> From<ParseIntError> for BIntError<T> {
    fn from(e: ParseIntError) -> Self {
        Self::Parse(e)
    }
}

macro_rules! bounded_int {
    ($name:ident, $t:ty, $tests:ident) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name<const MIN: $t, const MAX: $t> {
            value: $t,
        }

        impl<const MIN: $t, const MAX: $t> $name<MIN, MAX> {
            pub const MIN: $t = MIN;
            pub const MAX: $t = MAX;

            const BOUNDS_OK: () = assert!(
                MIN <= MAX,
                concat!(stringify!($name), " bounds are invalid: MIN > MAX")
            );

            pub const fn from_const(value: $t) -> Self {
                let () = Self::BOUNDS_OK;
                assert!(
                    value >= MIN,
                    concat!("value is below ", stringify!($name), "'s MIN")
                );
                assert!(
                    value <= MAX,
                    concat!("value is above ", stringify!($name), "'s MAX")
                );
                Self { value }
            }

            pub const fn get(self) -> $t {
                self.value
            }
        }

        impl<const MIN: $t, const MAX: $t> TryFrom<$t> for $name<MIN, MAX> {
            type Error = BIntError<$t>;

            fn try_from(value: $t) -> Result<Self, Self::Error> {
                let () = Self::BOUNDS_OK;
                if value < MIN {
                    Err(BIntError::TooSmall {
                        min: MIN,
                        actual: value,
                    })
                } else if value > MAX {
                    Err(BIntError::TooLarge {
                        max: MAX,
                        actual: value,
                    })
                } else {
                    Ok(Self { value })
                }
            }
        }

        impl<const MIN: $t, const MAX: $t> FromStr for $name<MIN, MAX> {
            type Err = BIntError<$t>;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::try_from(s.parse::<$t>()?)
            }
        }

        impl<const MIN: $t, const MAX: $t> From<$name<MIN, MAX>> for $t {
            fn from(n: $name<MIN, MAX>) -> Self {
                n.value
            }
        }

        impl<const MIN: $t, const MAX: $t> fmt::Display for $name<MIN, MAX> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.value, f)
            }
        }

        impl<const MIN: $t, const MAX: $t> fmt::Debug for $name<MIN, MAX> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(&self.value, f)
            }
        }

        impl<const MIN: $t, const MAX: $t> PartialEq<$t> for $name<MIN, MAX> {
            fn eq(&self, other: &$t) -> bool {
                self.value == *other
            }
        }

        impl<const MIN: $t, const MAX: $t> PartialOrd<$t> for $name<MIN, MAX> {
            fn partial_cmp(&self, other: &$t) -> Option<std::cmp::Ordering> {
                self.value.partial_cmp(other)
            }
        }

        #[cfg(test)]
        mod $tests {
            use super::*;

            type Full = $name<{ <$t>::MIN }, { <$t>::MAX }>;
            type Small = $name<2, 5>;

            #[test]
            fn const_construction_within_bounds() {
                let n: Small = const { $name::from_const(3) };
                assert_eq!(n.get(), 3);
            }

            #[test]
            fn exact_bounds_are_inclusive() {
                assert!(Small::try_from(2).is_ok());
                assert!(Small::try_from(5).is_ok());
            }

            #[test]
            fn too_small() {
                assert_eq!(
                    Small::try_from(1),
                    Err(BIntError::TooSmall { min: 2, actual: 1 })
                );
            }

            #[test]
            fn too_large() {
                assert_eq!(
                    Small::try_from(6),
                    Err(BIntError::TooLarge { max: 5, actual: 6 })
                );
            }

            #[test]
            fn full_range() {
                assert_eq!(Full::try_from(<$t>::MIN).unwrap(), <$t>::MIN);
                assert_eq!(Full::try_from(<$t>::MAX).unwrap(), <$t>::MAX);
            }

            #[test]
            fn parse() {
                assert_eq!("4".parse::<Small>().unwrap(), 4);
                assert_eq!(
                    "9".parse::<Small>(),
                    Err(BIntError::TooLarge { max: 5, actual: 9 })
                );
                assert!(matches!("four".parse::<Small>(), Err(BIntError::Parse(_))));
            }

            #[test]
            fn compares_with_inner() {
                let n: Small = const { $name::from_const(4) };
                assert!(n < 5);
                assert!(n > 3);
                assert_eq!(<$t>::from(n), 4);
            }

            #[test]
            #[should_panic(expected = "above")]
            fn from_const_at_runtime_panics() {
                let _ = Small::from_const(6);
            }
        }
    };
}

bounded_int!(BI8, i8, bi8_tests);
bounded_int!(BI16, i16, bi16_tests);
bounded_int!(BI32, i32, bi32_tests);
bounded_int!(BI64, i64, bi64_tests);
bounded_int!(BI128, i128, bi128_tests);
bounded_int!(BIsize, isize, bisize_tests);
bounded_int!(BU8, u8, bu8_tests);
bounded_int!(BU16, u16, bu16_tests);
bounded_int!(BU32, u32, bu32_tests);
bounded_int!(BU64, u64, bu64_tests);
bounded_int!(BU128, u128, bu128_tests);
bounded_int!(BUsize, usize, busize_tests);

#[cfg(test)]
mod signed_tests {
    use super::*;

    #[test]
    fn negative_bounds() {
        let n: BI32<-10, -1> = const { BI32::from_const(-5) };
        assert_eq!(n, -5);
        assert_eq!(
            BI32::<-10, -1>::try_from(0),
            Err(BIntError::TooLarge { max: -1, actual: 0 })
        );
        assert_eq!(
            "-11".parse::<BI8<-10, -1>>(),
            Err(BIntError::TooSmall {
                min: -10,
                actual: -11
            })
        );
    }

    #[test]
    fn unsigned_rejects_negative_text() {
        assert!(matches!(
            "-1".parse::<BU32<0, 10>>(),
            Err(BIntError::Parse(_))
        ));
    }
}
