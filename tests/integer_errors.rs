use simd_json::{ErrorType, to_owned_value};

#[test]
fn invalid_integers_report_the_offending_byte() {
    for (number, offset) in [
        ("00", 1),
        ("01", 1),
        ("-01", 2),
        ("--1", 1),
        ("0x12", 1),
        ("-3x", 2),
        ("123456789012345678x", 18),
    ] {
        for (input, start) in [(number.to_owned(), 0), (format!("[{number}]"), 1)] {
            let mut bytes = input.into_bytes();
            let index = start + offset;
            let offending = char::from(bytes[index]);
            let err = to_owned_value(&mut bytes).unwrap_err();
            assert_eq!(err.error(), &ErrorType::InvalidNumber, "{number}");
            assert_eq!(err.index(), index, "{number}");
            assert_eq!(err.character(), Some(offending), "{number}");
        }
    }
}

#[test]
fn missing_digits_after_minus() {
    let mut bytes = *b"[-]";
    let err = to_owned_value(&mut bytes).unwrap_err();
    assert_eq!(err.error(), &ErrorType::InvalidNumber);
    assert_eq!(err.index(), 2);
    assert_eq!(err.character(), Some(']'));
}

#[cfg(not(any(feature = "128bit", feature = "big-int-as-float")))]
#[test]
fn integers_outside_the_64_bit_range_are_rejected() {
    for number in ["18446744073709551616", "-9223372036854775809"] {
        let mut bytes = number.as_bytes().to_vec();
        let err = to_owned_value(&mut bytes).unwrap_err();
        assert!(
            matches!(err.error(), ErrorType::InvalidNumber | ErrorType::Overflow),
            "{number}: {err}"
        );
    }
}
