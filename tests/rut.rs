//! Behavior vector tests for the core Chilean RUT value object.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laracrust_rut::globals::{self, DEFAULT_DUMMY_NUMS};
use laracrust_rut::{Rut, RutError, RutFormat};

static GLOBALS_LOCK: Mutex<()> = Mutex::new(());

/// Serializes tests that read or mutate process globals and restores defaults on drop.
struct GlobalsGuard {
    _lock: MutexGuard<'static, ()>,
}

impl Drop for GlobalsGuard {
    fn drop(&mut self) {
        globals::reset();
    }
}

/// Acquires the process-wide globals test lock and ensures clean defaults before returning.
fn lock_globals() -> GlobalsGuard {
    let lock = GLOBALS_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    globals::reset();
    GlobalsGuard { _lock: lock }
}

#[test]
fn module_11_verification_digit_vectors() {
    assert_eq!(Rut::verify_digit_of(18_765_432), '7');
    assert_eq!(Rut::verify_digit_of(99_637_702), '4');
    assert_eq!(Rut::verify_digit_of(10_000), '5');
    assert_eq!(Rut::verify_digit_of(0), '0');
    assert_eq!(Rut::verify_digit_of(63_763_609), 'K');
    assert_eq!(Rut::verify_digit_of(53_851_562), '0');
}

#[test]
fn from_num_computes_vd_and_formats() {
    let _guard = lock_globals();

    assert_eq!(Rut::from_num(0).format(), "0-0");
    assert_eq!(Rut::from_num(10_000).format(), "10.000-5");
    assert_eq!(Rut::from_num(99_637_702).format(), "99.637.702-4");
    assert_eq!(Rut::from_num(18_765_432).format(), "18.765.432-7");
}

#[test]
fn split_and_parse_strip_non_rut_characters() {
    let _guard = lock_globals();

    assert_eq!(Rut::split("996377024"), Ok((99_637_702, '4')));

    // All non-[0-9kK] chars are stripped; the leading '4' is a digit and stays, matching PHP Rut::split.
    assert_eq!(Rut::split("!4!@&8250863*-4!"), Ok((48_250_863, '4')));
    let parsed_dirty = Rut::parse("!4!@&8250863*-4!").expect("dirty RUT string parses");
    assert_eq!(parsed_dirty.num, 48_250_863);
    assert_eq!(parsed_dirty.vd, "4");
    assert!(parsed_dirty.is_valid());

    // FromStr delegates to Rut::parse.
    let from_str: Rut = "18.765.432-7"
        .parse()
        .expect("FromStr parses formatted RUT");
    assert_eq!(from_str, Rut::new(18_765_432, '7'));

    // Interior 'k' or u32 overflow produces RutError::Invalid.
    assert_eq!(Rut::split("kk"), Err(RutError::Invalid));
    assert_eq!(Rut::split("99999999999999-1"), Err(RutError::Invalid));
}

#[test]
fn range_gates_enforce_min_and_max() {
    let _guard = lock_globals();

    let below_min = Rut::from_num(99_999);
    assert!(!below_min.is_valid());
    assert!(below_min.is_invalid());
    assert_eq!(below_min.validate(), Err(RutError::Invalid));
    assert!(!Rut::check("99999-7"));

    let at_min = Rut::from_num(100_000);
    assert!(at_min.is_valid());
    assert!(!at_min.is_invalid());
    assert_eq!(at_min.validate(), Ok(&at_min));
    assert!(Rut::check(&at_min.format_strict()));

    let at_max = Rut::from_num(200_000_000);
    assert!(at_max.is_valid());
    assert!(!at_max.is_invalid());
    assert_eq!(at_max.validate(), Ok(&at_max));
    assert!(Rut::check(&at_max.format_strict()));

    let above_max = Rut::from_num(200_000_001);
    assert!(!above_max.is_valid());
    assert!(above_max.is_invalid());
    assert_eq!(above_max.validate(), Err(RutError::Invalid));
    assert!(!Rut::check(&above_max.format_strict()));
}

#[test]
fn check_and_validate_detect_wrong_vd_and_malformed_inputs() {
    let _guard = lock_globals();

    assert!(Rut::check("996377024"));
    assert!(Rut::check("99.637.702-4"));
    assert!(Rut::check("63.763.609-k"));
    assert!(!Rut::check("996377020"));
    assert!(!Rut::check("0"));
    assert!(!Rut::check(""));
    assert!(!Rut::check("invalid"));

    let bad_vd = Rut::new(99_637_702, '0');
    assert!(bad_vd.is_invalid());
    let err = bad_vd.validate().unwrap_err();
    assert_eq!(err, RutError::Invalid);
    assert_eq!(err.to_string(), "The given RUT is invalid.");

    let multi_char_vd = Rut {
        num: 18_765_432,
        vd: "77".to_owned(),
    };
    assert!(multi_char_vd.is_invalid());
}

#[test]
fn formats_strict_basic_raw_and_display() {
    let _guard = lock_globals();

    let rut = Rut::from_num(18_765_432);
    assert_eq!(rut.format(), "18.765.432-7");
    assert_eq!(rut.to_string(), "18.765.432-7");
    assert_eq!(rut.format_strict(), "18.765.432-7");
    assert_eq!(rut.format_basic(), "18765432-7");
    assert_eq!(rut.format_raw(), "187654327");
    assert_eq!(rut.format_with(RutFormat::Strict), "18.765.432-7");
    assert_eq!(rut.format_with(RutFormat::Basic), "18765432-7");
    assert_eq!(rut.format_with(RutFormat::Raw), "187654327");

    let zero_vd = Rut::new(53_851_562, '0');
    assert_eq!(zero_vd.format_strict(), "53.851.562-0");
    assert_eq!(zero_vd.format_basic(), "53851562-0");
    assert_eq!(zero_vd.format_raw(), "538515620");

    globals::set_default_format(RutFormat::Raw);
    assert_eq!(zero_vd.format(), "538515620");
    assert_eq!(zero_vd.to_string(), "538515620");
}

#[test]
fn rut_format_from_str_is_case_insensitive() {
    assert_eq!("strict".parse::<RutFormat>(), Ok(RutFormat::Strict));
    assert_eq!("STRICT".parse::<RutFormat>(), Ok(RutFormat::Strict));
    assert_eq!("Basic".parse::<RutFormat>(), Ok(RutFormat::Basic));
    assert_eq!("RAW".parse::<RutFormat>(), Ok(RutFormat::Raw));
    assert!("dotted".parse::<RutFormat>().is_err());
}

#[test]
fn category_boundaries_match_base_constants_without_requiring_valid_vd() {
    let _guard = lock_globals();

    // Person: < INVESTOR_BASE (46M)
    assert!(Rut::new(Rut::INVESTOR_BASE - 1, 'X').is_person());
    assert!(!Rut::new(Rut::INVESTOR_BASE, 'X').is_person());

    // Investor: [46M, 47M)
    assert!(!Rut::new(Rut::INVESTOR_BASE - 1, 'X').is_investor());
    assert!(Rut::new(Rut::INVESTOR_BASE, 'X').is_investor());
    assert!(Rut::new(Rut::INVESTMENT_COMPANY_BASE - 1, 'X').is_investor());
    assert!(!Rut::new(Rut::INVESTMENT_COMPANY_BASE, 'X').is_investor());

    // Investment company: [47M, 48M)
    assert!(!Rut::new(Rut::INVESTMENT_COMPANY_BASE - 1, 'X').is_investment_company());
    assert!(Rut::new(Rut::INVESTMENT_COMPANY_BASE, 'X').is_investment_company());
    assert!(Rut::new(Rut::CONTINGENCY_BASE - 1, 'X').is_investment_company());
    assert!(!Rut::new(Rut::CONTINGENCY_BASE, 'X').is_investment_company());

    // Contingency: [48M, 60M)
    assert!(!Rut::new(Rut::CONTINGENCY_BASE - 1, 'X').is_contingency());
    assert!(Rut::new(Rut::CONTINGENCY_BASE, 'X').is_contingency());
    assert!(Rut::new(Rut::COMPANY_BASE - 1, 'X').is_contingency());
    assert!(!Rut::new(Rut::COMPANY_BASE, 'X').is_contingency());

    // Company: [60M, 100M)
    assert!(!Rut::new(Rut::COMPANY_BASE - 1, 'X').is_company());
    assert!(Rut::new(Rut::COMPANY_BASE, 'X').is_company());
    assert!(Rut::new(Rut::TEMPORAL_BASE - 1, 'X').is_company());
    assert!(!Rut::new(Rut::TEMPORAL_BASE, 'X').is_company());

    // Temporal: >= 100M, Permanent: < 100M
    assert!(!Rut::new(Rut::TEMPORAL_BASE - 1, 'X').is_temporal());
    assert!(Rut::new(Rut::TEMPORAL_BASE, 'X').is_temporal());
    assert!(Rut::new(Rut::MAX, 'X').is_temporal());
    assert!(Rut::new(Rut::TEMPORAL_BASE - 1, 'X').is_permanent());
    assert!(!Rut::new(Rut::TEMPORAL_BASE, 'X').is_permanent());
}

#[test]
fn constructor_normalizes_vd_case_per_global_uppercase() {
    let _guard = lock_globals();

    assert!(globals::is_uppercase());
    let upper = Rut::new(63_763_609, 'k');
    assert_eq!(upper.vd, "K");
    assert!(upper.is_valid());

    globals::set_uppercase(false);
    assert!(!globals::is_uppercase());

    let lower = Rut::new(63_763_609, 'K');
    assert_eq!(lower.vd, "k");
    assert!(lower.is_valid());

    let lower_from_num = Rut::from_num(63_763_609);
    assert_eq!(lower_from_num.vd, "k");

    let lower_parsed = Rut::parse("63.763.609-K").expect("parses with uppercase disabled");
    assert_eq!(lower_parsed.vd, "k");
}

#[test]
fn empty_error_includes_valid_char_count() {
    let err_zero = Rut::split("invalid").unwrap_err();
    assert_eq!(err_zero, RutError::Empty { chars: 0 });
    assert_eq!(
        err_zero.to_string(),
        "The RUT needs at least 7 valid characters, 0 given."
    );

    let err_one = Rut::split("0-MD").unwrap_err();
    assert_eq!(err_one, RutError::Empty { chars: 1 });
    assert_eq!(
        err_one.to_string(),
        "The RUT needs at least 7 valid characters, 1 given."
    );

    let err_parse = Rut::parse("1").unwrap_err();
    assert_eq!(err_parse, RutError::Empty { chars: 1 });
    assert_eq!(
        err_parse.to_string(),
        "The RUT needs at least 7 valid characters, 1 given."
    );
}

#[test]
fn is_equal_to_matches_across_differently_formatted_parses() {
    let _guard = lock_globals();

    let strict = Rut::parse("18.765.432-7").expect("strict format parses");
    let basic = Rut::parse("18765432-7").expect("basic format parses");
    let raw = Rut::parse("187654327").expect("raw format parses");
    let computed = Rut::from_num(18_765_432);
    let other = Rut::parse("72.611.521-4").expect("other RUT parses");

    assert!(strict.is_equal_to(&basic));
    assert!(strict.is_equal_to(&raw));
    assert!(strict.is_equal_to(&computed));
    assert!(!strict.is_not_equal_to(&raw));

    assert!(!strict.is_equal_to(&other));
    assert!(strict.is_not_equal_to(&other));

    let lower_k = Rut::parse("63.763.609-k").expect("lowercase k parses");
    let upper_k = Rut::parse("63763609K").expect("uppercase K parses");
    assert!(lower_k.is_equal_to(&upper_k));

    let below_min = Rut::from_num(99_999);
    let parsed_below_min = Rut::parse("99999-7").expect("below-MIN RUT parses");
    assert!(below_min.is_equal_to(&parsed_below_min));
}

#[test]
fn globals_defaults_and_dummy_blacklist_accessors() {
    let _guard = lock_globals();

    assert_eq!(globals::default_format(), RutFormat::Strict);
    assert!(globals::is_uppercase());
    assert_eq!(globals::json_format(), None);
    assert!(!globals::blacklist_enabled());
    assert_eq!(globals::dummy_nums(), DEFAULT_DUMMY_NUMS.to_vec());
    assert_eq!(globals::dummy_nums().len(), 23);

    assert!(!globals::is_blacklisted(11_111_111));

    globals::set_blacklist_enabled(true);
    assert!(globals::blacklist_enabled());
    assert!(globals::is_blacklisted(11_111_111));
    assert!(globals::is_blacklisted(99_999_999));
    assert!(!globals::is_blacklisted(18_765_432));

    globals::set_dummy_nums([18_765_432]);
    assert!(globals::is_blacklisted(18_765_432));
    assert!(!globals::is_blacklisted(11_111_111));

    globals::reset_dummy_nums();
    assert_eq!(globals::dummy_nums(), DEFAULT_DUMMY_NUMS.to_vec());

    globals::set_json_format(Some(RutFormat::Raw));
    assert_eq!(globals::json_format(), Some(RutFormat::Raw));
}

#[test]
fn serde_serializes_to_json_string_in_active_format() {
    let _guard = lock_globals();

    let rut = Rut::from_num(12_345_678);

    // json_format global is None: Serialize falls back to the strict default_format.
    assert_eq!(
        serde_json::to_string(&rut).expect("Rut serializes"),
        "\"12.345.678-5\""
    );

    globals::set_json_format(Some(RutFormat::Basic));
    assert_eq!(
        serde_json::to_string(&rut).expect("Rut serializes"),
        "\"12345678-5\""
    );

    globals::set_json_format(Some(RutFormat::Raw));
    assert_eq!(
        serde_json::to_string(&rut).expect("Rut serializes"),
        "\"123456785\""
    );

    globals::set_json_format(None);
    assert_eq!(
        serde_json::to_string(&rut).expect("Rut serializes"),
        "\"12.345.678-5\""
    );

    // Round-trip: the serialized strict string deserializes to an equal Rut.
    let json = serde_json::to_string(&rut).expect("Rut serializes");
    let round_tripped: Rut = serde_json::from_str(&json).expect("JSON string deserializes");
    assert!(rut.is_equal_to(&round_tripped));
}

#[test]
fn serde_deserializes_from_formatted_string_and_integer() {
    let _guard = lock_globals();

    let strict: Rut = serde_json::from_str("\"18.765.432-7\"").expect("strict string deserializes");
    assert_eq!(strict, Rut::new(18_765_432, '7'));

    // Dirty strings deserialize like PHP split: all non-[0-9kK] chars are stripped.
    let dirty: Rut =
        serde_json::from_str("\"!4!@&8250863*-4!\"").expect("dirty string deserializes");
    assert_eq!(dirty.num, 48_250_863);
    assert_eq!(dirty.vd, "4");

    // A bare JSON integer computes its VD with the module-11 algorithm.
    let integer: Rut = serde_json::from_str("18765432").expect("bare integer deserializes");
    assert_eq!(integer, Rut::from_num(18_765_432));
    assert_eq!(integer.vd, "7");

    // The integer path also works through a serde_json::Value.
    let value: Rut =
        serde_json::from_value(serde_json::json!(99_637_702)).expect("Value integer deserializes");
    assert_eq!(value, Rut::from_num(99_637_702));
    assert_eq!(value.vd, "4");

    let upper_k: Rut = serde_json::from_str("\"63.763.609-K\"").expect("K string deserializes");
    assert_eq!(upper_k.vd, "K");
}

#[test]
fn serde_deserialize_errors_carry_rut_error_text() {
    let _guard = lock_globals();

    let err = serde_json::from_str::<Rut>("\"invalid\"").expect_err("empty input rejected");
    assert!(
        err.to_string()
            .contains("The RUT needs at least 7 valid characters, 0 given.")
    );

    let err = serde_json::from_str::<Rut>("\"1\"").expect_err("single-char input rejected");
    assert!(
        err.to_string()
            .contains("The RUT needs at least 7 valid characters, 1 given.")
    );

    // An integer above u32::MAX cannot be a RUT number.
    let err = serde_json::from_str::<Rut>("99999999999").expect_err("u32 overflow rejected");
    assert!(err.to_string().contains("The given RUT is invalid."));
}
