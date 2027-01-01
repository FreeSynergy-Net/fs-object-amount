//! Rows of the amount: an exact bounded decimal, written back as it was read.

use std::collections::HashSet;

use fs_object_amount::{AMOUNT_DIGITS_MAX, AMOUNT_SCALE_MAX, Amount, AmountProblem};

fn amount(text: &str) -> Amount {
    Amount::parse(text).unwrap()
}

#[test]
fn an_amount_is_written_back_as_it_was_read() {
    for text in [
        "0",
        "1",
        "250",
        "-3",
        "0.5",
        "1.50",
        "-0.25",
        "123456789012345678",
        "0.000000000001",
    ] {
        assert_eq!(amount(text).to_string(), text, "{text}");
    }
    assert_eq!(
        (amount("1.50").mantissa(), amount("1.50").scale()),
        (150, 2)
    );
}

#[test]
fn equal_numbers_are_equal_amounts_and_hash_alike() {
    assert_eq!(amount("1.5"), amount("1.50"));
    assert_eq!(amount("2"), amount("2.000"));
    assert!(amount("0.5") < amount("0.51"));
    assert!(amount("-1") < amount("0"));
    let mut set = HashSet::new();
    set.insert(amount("1.5"));
    assert!(set.contains(&amount("1.50")));
    assert_ne!(amount("1.5"), amount("1.6"));
}

#[test]
fn an_amount_refuses_what_is_no_plain_decimal() {
    for bad in [
        "+1", "01", "00", "-0", "-", ".5", "5.", "1,5", "1e3", " 1", "1 ", "1.2.3", "0x10", "٣",
    ] {
        assert_eq!(Amount::parse(bad), Err(AmountProblem::Character), "{bad:?}");
    }
    assert_eq!(Amount::parse(""), Err(AmountProblem::Empty));
}

#[test]
fn an_amount_is_bounded_in_digits_and_scale() {
    assert_eq!(AMOUNT_DIGITS_MAX, 18);
    assert!(Amount::parse("123456789012345678").is_ok());
    assert_eq!(
        Amount::parse("1234567890123456789"),
        Err(AmountProblem::TooLong)
    );
    assert_eq!(
        Amount::parse("0.1234567890123"),
        Err(AmountProblem::OutOfRange)
    );
    assert_eq!(AMOUNT_SCALE_MAX, 12);
    assert!(Amount::parse("0.123456789012").is_ok());
    // 18 digits that are above i64
    assert_eq!(
        Amount::parse("999999999999999999").map(|a| a.mantissa()),
        Ok(999_999_999_999_999_999)
    );
}

#[test]
fn an_amount_made_from_parts_keeps_the_bounds() {
    assert_eq!(Amount::from_parts(150, 2).unwrap().to_string(), "1.50");
    assert_eq!(Amount::from_parts(-5, 1).unwrap().to_string(), "-0.5");
    assert_eq!(Amount::from_parts(0, 3).unwrap().to_string(), "0.000");
    assert_eq!(Amount::from_parts(1, 13), Err(AmountProblem::OutOfRange));
    assert_eq!(
        Amount::from_parts(1_000_000_000_000_000_000, 0),
        Err(AmountProblem::TooLong)
    );
    assert_eq!(
        Amount::from_parts(999_999_999_999_999_999, 0)
            .unwrap()
            .mantissa(),
        999_999_999_999_999_999
    );
}
