# The amount

`Amount::from(minor_unit_count)` makes an amount of that many minor units, and `minor_unit_count`
hands the count back. `Amount::default()` is zero. Two amounts add up with `+` to the sum of their
minor units, and an amount reads as its count of minor units.
