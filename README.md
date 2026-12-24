# at-uid-check

A dependency-free Rust library for offline validation of Austrian VAT
identification numbers (UID, Umsatzsteuer-Identifikationsnummer, or ATU
number).

The crate checks the `ATU` + eight-digit structure and the official check
digit. It supports `no_std`, performs no allocation or network requests, and
returns detailed errors. Validated values have a canonical, fixed-size
representation.

## Use

Add the library to `Cargo.toml`:

```toml
[dependencies]
at-uid-check = "0.1.0"
```

Parse and retain a validated UID:

```rust
use at_uid_check::Uid;

let uid = Uid::parse(" atu 102 230 06 ")?;
assert_eq!(uid.as_str(), "ATU10223006");
assert_eq!(uid.digits(), "10223006");
assert_eq!(uid.check_digit(), 6);
assert_eq!(uid.as_bytes(), b"ATU10223006");

// Display and FromStr use the same canonical representation.
assert_eq!(uid.to_string(), "ATU10223006");
assert_eq!("U10223006".parse::<Uid>()?, uid);

# Ok::<(), at_uid_check::Error>(())
```

Check without retaining the value:

```rust
use at_uid_check::{is_valid, validate, Error};

assert_eq!(validate("ATU10223006"), Ok(()));
assert!(is_valid("U10223006"));
assert!(!is_valid("ATU10223007"));

match validate("ATU10223007") {
    Err(Error::InvalidChecksum { expected, actual }) => {
        assert_eq!(expected, 6);
        assert_eq!(actual, 7);
    }
    result => panic!("unexpected result: {result:?}"),
}
```

## Accepted input

The parser accepts:

- Full form: `ATU10223006`.
- National form: `U10223006`.
- ASCII uppercase or lowercase prefix letters.
- Unicode whitespace before, after, or between the other characters.

Whitespace is removed before validation. The numeric part must contain exactly
eight ASCII digits. Other punctuation, letters, and non-ASCII digits are
rejected. `Uid::parse` always returns the canonical 11-byte `ATU` form.

| Input | Result |
| --- | --- |
| `ATU10223006` | Valid |
| `u 102 230 06` | Valid; canonical form `ATU10223006` |
| `ATU10223007` | Invalid checksum |
| `DEU10223006` | Invalid prefix |
| `ATU1022３006` | Invalid digit: full-width `３` is not an ASCII digit |

## Errors

`Uid::parse` and `validate` return `Result<_, Error>`. `Error` implements
`Display`, `core::error::Error`, and `std::error::Error` through the standard
conversion of the core trait.

| Variant | Meaning |
| --- | --- |
| `Empty` | No non-whitespace characters were supplied. |
| `InvalidLength` | The input does not contain nine or eleven non-whitespace characters. |
| `InvalidPrefix` | The full or national prefix is wrong; includes the character and byte offset. |
| `InvalidDigit` | The numeric part contains a non-ASCII digit; includes the character and byte offset. |
| `InvalidChecksum` | The final digit is wrong; includes the required and supplied digits. |

Character offsets are zero-based **byte offsets in the original input**, not
offsets after whitespace removal. This lets applications point directly to the
offending source text.

## Check-digit algorithm

The final digit is calculated from the preceding seven digits. Count those
seven positions from one:

1. Keep the digits at positions 1, 3, 5, and 7 unchanged.
2. Double each digit at positions 2, 4, and 6. If the product has two decimal
   digits, add those digits. For example, `2 × 7 = 14`, which contributes
   `1 + 4 = 5`.
3. Sum all seven weighted values and add the Austrian constant `4`.
4. Calculate `(10 - (sum % 10)) % 10` and compare the result with the final
   digit.

For the official BMF example `ATU10223006`:

```text
Body digits:          1  0  2  2  3  0  0
Weighted values:      1  0  2  4  3  0  0
Weighted sum:         10
Plus constant:        10 + 4 = 14
Required check digit: (10 - (14 % 10)) % 10 = 6
```

Source: Austrian Federal Ministry of Finance, [Information über die
Konstruktionsregeln der Umsatzsteuer-Identifikationsnummern (UID), November
2020](https://www.bmf.gv.at/dam/jcr:d6794f8f-d321-43df-9840-1a841f9bf5dc/BMF_UID_Konstruktionsregeln_Stand_November%202020.2025-01-16-13-53-47.pdf).

## Registration checks

A successful result confirms the syntax and check digit. It does not confirm
that the UID was issued, belongs to a particular business, or is currently
registered. Use the European Commission's
[VIES](https://ec.europa.eu/taxation_customs/vies/) or Austria's FinanzOnline
confirmation procedure when registration status is required.

## `no_std`

The crate has `#![no_std]`, has no dependencies, and uses only fixed-size
storage. It works with Rust 1.81 or newer. No feature flags are necessary.

## Development

Run all unit, integration, and documentation tests:

```console
cargo test
```

Check formatting, documentation, and common lints:

```console
cargo fmt --check
cargo clippy --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

## Publish to crates.io

Review the package contents and run the complete publishing dry run:

```console
cargo package --list
cargo publish --dry-run
```

After logging in with a crates.io API token and reviewing the package, publish
with:

```console
cargo publish
```

Publishing requires ownership of the crate name. A published version cannot be
replaced.

## Security

See [SECURITY.md](SECURITY.md) for supported versions and private vulnerability
reporting. Dependabot and CodeQL check the repository automatically.

## License

MIT. See [LICENSE](LICENSE).
