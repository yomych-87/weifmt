# weifmt

Format wei amounts into decimal ether strings without touching floating
point. All math runs on `u128`, so 18-decimal values round-trip exactly.

    $ weifmt 1234500000000000000
    1.2345

Build with `cargo build --release`, test with `cargo test`. Pass
`--decimals N` to trim the fractional part to N digits; values are
truncated, never rounded.

License: MIT.
