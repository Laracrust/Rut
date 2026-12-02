//! Behavior tests for the random RUT generator, ported from PHP GeneratorTest.php.

use laracrust_rut::Rut;
use laracrust_rut::generator::{Generator, GeneratorError};

/// Number of draws sampled when asserting each category window.
const SAMPLE: usize = 200;

/// Asserts every RUT sampled from `generator` has its number inside `min`..=`max`.
///
/// Uses a non-unique generator, so `make()` can never fail.
fn assert_window(generator: Generator, min: u32, max: u32) {
    let ruts = generator
        .with_iterations(SAMPLE)
        .make()
        .expect("non-unique make never fails");

    assert_eq!(ruts.len(), SAMPLE);

    for rut in ruts {
        assert!(
            (min..=max).contains(&rut.num),
            "{} outside {min}..={max}",
            rut.num
        );
    }
}

#[test]
fn builder_is_immutable_and_consuming() {
    let base = Generator::default().with_iterations(3);
    let derived = base.between(10_000, 10_000).unique();

    // The derived builder applies its own window; the receiver keeps its settings.
    assert_eq!(derived.make_one().num, 10_000);
    assert_eq!(base.make().expect("base settings still work").len(), 3);
}

#[test]
fn make_one_returns_valid_rut() {
    for _ in 0..SAMPLE {
        assert!(Generator::default().make_one().is_valid());
    }
}

#[test]
fn default_make_returns_15_ruts() {
    let ruts = Generator::default().make().expect("default make works");

    assert_eq!(ruts.len(), 15);
}

#[test]
fn make_returns_the_requested_iteration_count() {
    let ten = Generator::default()
        .with_iterations(10)
        .make()
        .expect("make works");
    assert_eq!(ten.len(), 10);

    // PHP test_doesnt_throws: possible (10) is never below the iterations (10 and 9).
    let tight = Generator::default()
        .between(10_000, 10_010)
        .with_iterations(10)
        .make()
        .expect("possible == iterations is allowed");
    assert_eq!(tight.len(), 10);

    let below = Generator::default()
        .between(10_000, 10_010)
        .with_iterations(9)
        .make()
        .expect("possible > iterations is allowed");
    assert_eq!(below.len(), 9);
}

#[test]
fn makes_people_ruts() {
    assert_window(
        Generator::default().as_people(),
        Rut::MIN,
        Rut::INVESTOR_BASE - 1,
    );
}

#[test]
fn makes_investor_ruts() {
    assert_window(
        Generator::default().as_investors(),
        Rut::INVESTOR_BASE,
        Rut::INVESTMENT_COMPANY_BASE - 1,
    );
}

#[test]
fn makes_investment_companies_ruts() {
    assert_window(
        Generator::default().as_investment_companies(),
        Rut::INVESTMENT_COMPANY_BASE,
        Rut::CONTINGENCY_BASE - 1,
    );
}

#[test]
fn makes_contingency_ruts() {
    assert_window(
        Generator::default().as_contingency(),
        Rut::CONTINGENCY_BASE,
        Rut::COMPANY_BASE - 1,
    );
}

#[test]
fn makes_company_ruts() {
    assert_window(
        Generator::default().as_companies(),
        Rut::COMPANY_BASE,
        Rut::TEMPORAL_BASE - 1,
    );
}

#[test]
fn makes_temporal_ruts() {
    assert_window(
        Generator::default().as_temporal(),
        Rut::TEMPORAL_BASE,
        Rut::MAX,
    );
}

#[test]
fn makes_definitive_ruts() {
    assert_window(
        Generator::default().as_definitive(),
        Rut::MIN,
        Rut::TEMPORAL_BASE - 1,
    );
}

#[test]
fn makes_any_ruts() {
    assert_window(Generator::default().as_anything(), Rut::MIN, Rut::MAX);
}

#[test]
fn makes_rut_between_two_equal_numbers() {
    let rut = Generator::default().between(10_000, 10_000).make_one();

    assert_eq!(rut.num, 10_000);
}

#[test]
fn between_clamps_inverted_negative_and_oversized_bounds() {
    // max clamps up to min, so the window collapses to the single number 50.
    assert_eq!(
        Generator::default().between(50, 40).make_one().num,
        50,
        "inverted bounds collapse to min"
    );

    // min clamps to 0, so negative bounds draw from 0..=10.
    for _ in 0..SAMPLE {
        let num = Generator::default().between(-10, 10).make_one().num;
        assert!(num <= 10, "negative min did not clamp to 0: {num}");
    }

    // Both negative bounds collapse the window to the number 0.
    assert_eq!(Generator::default().between(-5, -7).make_one().num, 0);

    // Bounds above u32::MAX clamp down to u32::MAX, the widest number Rut can hold.
    assert_eq!(
        Generator::default()
            .between(9_000_000_000_000, 9_100_000_000_000)
            .make_one()
            .num,
        u32::MAX
    );
}

#[test]
fn unique_ruts_never_repeat() {
    let ruts = Generator::default()
        .unique()
        .between(10_000, 10_010)
        .with_iterations(10)
        .make()
        .expect("10 unique iterations fit the 11-number window");

    assert_eq!(ruts.len(), 10);

    let mut nums: Vec<u32> = ruts.iter().map(|rut| rut.num).collect();
    nums.sort_unstable();
    nums.dedup();
    assert_eq!(nums.len(), 10, "unique generation produced repeats");
}

#[test]
fn iterations_below_one_make_an_empty_vec() {
    let ruts = Generator::default()
        .with_iterations(0)
        .make()
        .expect("zero iterations make an empty Vec");

    assert!(ruts.is_empty());
}

#[test]
fn unique_with_window_below_iterations_errors_with_php_message() {
    let err = Generator::default()
        .unique()
        .between(10_000, 10_010)
        .with_iterations(11)
        .make()
        .expect_err("11 unique iterations exceed the possible 10");

    assert_eq!(
        err,
        GeneratorError::IterationsExceedRange {
            iterations: 11,
            possible: 10,
        }
    );
    assert_eq!(
        err.to_string(),
        "The set 11 iterations exceeds the possible 10 iterations."
    );
}
