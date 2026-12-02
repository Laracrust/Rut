//! Behavior tests for the SII fixed-value RUTs, ported from PHP StaticRutTest.php.

use laracrust_rut::Rut;
use laracrust_rut::static_rut::StaticRut;

/// Every static RUT paired with its value, verbatim from the PHP `StaticRut` enum.
const CASES: [(StaticRut, &str); 12] = [
    (StaticRut::TestCorporateReceiver, "77.777.777-7"),
    (StaticRut::TestCorporateReceiverSecondary, "88.888.888-8"),
    (StaticRut::GenericConsumer, "66.666.666-6"),
    (StaticRut::ForeignEntity, "55.555.555-5"),
    (StaticRut::ForeignInvestor, "44.444.444-4"),
    (StaticRut::DigitalContentMonetization, "44.444.447-9"),
    (StaticRut::TaxAuthority, "60.803.000-K"),
    (StaticRut::NationalTreasury, "60.805.000-0"),
    (StaticRut::FinanceUndersecretariat, "60.801.000-9"),
    (StaticRut::CivilRegistry, "61.002.000-3"),
    (StaticRut::BudgetOffice, "60.802.000-4"),
    (StaticRut::CustomsService, "60.804.000-5"),
];

#[test]
fn values_match_the_php_enum_verbatim() {
    for (static_rut, value) in CASES {
        assert_eq!(static_rut.value(), value);
    }
}

#[test]
fn to_rut_parses_equal_to_rut_parse_of_value() {
    for (static_rut, value) in CASES {
        let parsed = Rut::parse(value).expect("PHP static value parses");

        assert_eq!(static_rut.to_rut(), parsed);
    }
}

#[test]
fn to_rut_display_matches_the_value() {
    for (static_rut, value) in CASES {
        assert_eq!(static_rut.to_rut().to_string(), value);
    }
}

#[test]
fn to_rut_values_are_valid_ruts() {
    for (static_rut, value) in CASES {
        let rut = static_rut.to_rut();

        assert!(rut.is_valid(), "{value} should be a fully valid RUT");
        assert_eq!(rut.format_strict(), value);
    }
}
