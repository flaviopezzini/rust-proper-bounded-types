# proper-bounded-types

Strings and integers with bounds in their type. Out-of-range constants are compile errors; runtime values are checked on conversion.

## BString

`BString<MIN, MAX>`: length in chars within `MIN..=MAX`.

```rust
use proper_bounded_types::BString;

let name: BString<1, 100> = const { BString::from_static("Ada") };

let input: BString<1, 100> = user_input.try_into()?;

let bad: BString<1, 2> = const { BString::from_static("abc") };
// error[E0080]: evaluation panicked: string is longer than BString's MAX
```

## Integers

`BI8` … `BI128`, `BIsize`, `BU8` … `BU128`, `BUsize`: value within `MIN..=MAX`.

```rust
use proper_bounded_types::{BI32, BU8, BU16};

let percent: BI32<0, 100> = const { BI32::from_const(42) };
const PORT: BU16<1, 65535> = BU16::from_const(8080);

let age: BU8<0, 150> = "37".parse()?;

let bad: BI32<0, 100> = const { BI32::from_const(101) };
// error[E0080]: evaluation panicked: value is above BI32's MAX
```

## License

MIT
