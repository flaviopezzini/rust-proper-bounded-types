//! Types whose bounds are part of the type.
//!
//! - [`BString<MIN, MAX>`]: a string whose length in `char`s is within `MIN..=MAX`.
//! - [`BI8`], [`BI16`], [`BI32`], [`BI64`], [`BI128`], [`BIsize`],
//!   [`BU8`], [`BU16`], [`BU32`], [`BU64`], [`BU128`], [`BUsize`]:
//!   integers whose value is within `MIN..=MAX`.

pub mod bint;
pub mod bstring;

pub use bint::{
    BI8, BI16, BI32, BI64, BI128, BIntError, BIsize, BU8, BU16, BU32, BU64, BU128, BUsize,
};
pub use bstring::{BString, BStringError};
