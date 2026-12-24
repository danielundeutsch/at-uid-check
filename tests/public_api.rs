use at_uid_check::{is_valid, validate, Error, Uid};
use core::str::FromStr;

#[test]
fn accepts_the_bmf_worked_example() {
    let uid = Uid::parse("ATU10223006").unwrap();

    assert_eq!(uid.as_str(), "ATU10223006");
    assert_eq!(uid.as_bytes(), b"ATU10223006");
    assert_eq!(uid.digits(), "10223006");
    assert_eq!(uid.check_digit(), 6);
    assert_eq!(Uid::LENGTH, 11);
}

#[test]
fn accepts_full_national_and_ascii_lowercase_forms() {
    for input in [
        "ATU10223006",
        "U10223006",
        "atu10223006",
        "u10223006",
        "AtU10223006",
    ] {
        assert_eq!(Uid::parse(input).unwrap().as_str(), "ATU10223006");
    }
}

#[test]
fn ignores_ascii_and_unicode_whitespace_anywhere() {
    for input in [
        "  ATU10223006\t\r\n",
        "A T U 1 0 2 2 3 0 0 6",
        "\u{2003}atu\u{00a0}102\u{202f}230\u{2009}06 ",
        " U 102 230 06 ",
    ] {
        assert_eq!(Uid::parse(input).unwrap().as_str(), "ATU10223006");
    }
}

#[test]
fn accepts_independently_calculated_synthetic_vectors() {
    for input in ["ATU00000006", "ATU11111116", "ATU99999993"] {
        assert_eq!(validate(input), Ok(()), "input: {input}");
        assert!(is_valid(input), "input: {input}");
    }
}

#[test]
fn preserves_leading_zeroes() {
    let uid = Uid::parse("U00000006").unwrap();

    assert_eq!(uid.digits(), "00000006");
    assert_eq!(uid.as_bytes(), b"ATU00000006");
    assert_eq!(uid.check_digit(), 6);
}

#[test]
fn rejects_empty_and_whitespace_only_input() {
    for input in ["", " ", "\t\r\n", "\u{2003}\u{00a0}"] {
        assert_eq!(Uid::parse(input), Err(Error::Empty), "input: {input:?}");
    }
}

#[test]
fn reports_non_whitespace_character_count_for_invalid_lengths() {
    for length in [1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 30] {
        let input = "1".repeat(length);
        assert_eq!(
            Uid::parse(&input),
            Err(Error::InvalidLength { actual: length }),
            "input length: {length}"
        );
    }

    assert_eq!(
        Uid::parse(" A T U 1 0 2 2 3 0 0 6 7 "),
        Err(Error::InvalidLength { actual: 12 })
    );
}

#[test]
fn reports_the_first_incorrect_prefix_character() {
    let cases = [
        ("DEU10223006", 0, 'D'),
        ("AAU10223006", 1, 'A'),
        ("ATA10223006", 2, 'A'),
        ("X10223006", 0, 'X'),
        ("ÄTU10223006", 0, 'Ä'),
    ];

    for (input, index, character) in cases {
        assert_eq!(
            Uid::parse(input),
            Err(Error::InvalidPrefix { index, character }),
            "input: {input:?}"
        );
    }
}

#[test]
fn accepts_whitespace_inside_an_otherwise_correct_prefix() {
    assert_eq!(
        Uid::parse(" A T U 10223006").unwrap().as_str(),
        "ATU10223006"
    );
}

#[test]
fn rejects_non_digits_with_original_byte_offsets() {
    let cases = [
        ("ATU1022A006", 7, 'A'),
        ("ATU1022-006", 7, '-'),
        ("ATU1022３006", 7, '３'),
        (" ATU1022３006", 8, '３'),
        ("U1022A006", 5, 'A'),
    ];

    for (input, index, character) in cases {
        assert_eq!(
            Uid::parse(input),
            Err(Error::InvalidDigit { index, character }),
            "input: {input:?}"
        );
    }
}

#[test]
fn reports_required_and_supplied_checksum_digits() {
    assert_eq!(
        Uid::parse("ATU10223007"),
        Err(Error::InvalidChecksum {
            expected: 6,
            actual: 7,
        })
    );
    assert_eq!(
        validate("U00000000"),
        Err(Error::InvalidChecksum {
            expected: 6,
            actual: 0,
        })
    );
}

#[test]
fn boolean_helper_returns_false_for_every_error_kind() {
    for input in ["", "ATU123", "DEU10223006", "ATU1022A006", "ATU10223007"] {
        assert!(!is_valid(input), "input: {input}");
        assert!(validate(input).is_err(), "input: {input}");
    }
}

#[test]
fn validated_type_supports_common_standard_traits() {
    let parsed = Uid::from_str("u10223006").unwrap();
    let converted = Uid::try_from("ATU 102 230 06").unwrap();

    assert_eq!(parsed, converted);
    assert_eq!(parsed.as_ref(), "ATU10223006");
    assert_eq!(parsed.to_string(), "ATU10223006");
    assert_eq!(format!("{parsed:?}"), "Uid(\"ATU10223006\")");
    assert_eq!(parsed.clone(), copied(parsed));
    assert!(parsed < Uid::parse("ATU99999993").unwrap());
}

fn copied(uid: Uid) -> Uid {
    uid
}

#[test]
fn errors_have_clear_messages_and_implement_std_error() {
    let cases = [
        (Error::Empty, "the UID is empty or contains only whitespace"),
        (
            Error::InvalidLength { actual: 10 },
            "invalid UID length: expected 9 or 11 non-whitespace characters, found 10",
        ),
        (
            Error::InvalidPrefix {
                index: 2,
                character: 'X',
            },
            "invalid UID prefix at byte 2: expected `ATU` or `U`, found 'X'",
        ),
        (
            Error::InvalidDigit {
                index: 7,
                character: 'X',
            },
            "invalid UID digit at byte 7: expected an ASCII digit, found 'X'",
        ),
        (
            Error::InvalidChecksum {
                expected: 6,
                actual: 7,
            },
            "invalid UID checksum: expected check digit 6, found 7",
        ),
    ];

    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
        assert_std_error(&error);
        assert!(core::error::Error::source(&error).is_none());
    }
}

fn assert_std_error(error: &dyn std::error::Error) {
    assert!(error.source().is_none());
}
