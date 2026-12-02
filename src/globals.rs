//! Process-wide RUT formatting, casing, and dummy-blacklist settings.

use std::collections::BTreeSet;
use std::sync::{LazyLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::format::RutFormat;

/// Default list of 23 development (dummy) RUT numbers from Laragear Rut.
pub const DEFAULT_DUMMY_NUMS: [u32; 23] = [
    177_777, 233_333, 466_666, 522_222, 699_999, 755_555, 811_111, 988_888, 1_777_777, 2_333_333,
    4_666_666, 5_222_222, 6_999_999, 7_555_555, 8_111_111, 9_888_888, 11_111_111, 22_222_222,
    33_333_333, 76_000_000, 77_777_777, 88_888_888, 99_999_999,
];

/// Holds process-wide defaults configured at application boot.
#[derive(Debug, Clone)]
struct Globals {
    default_format: RutFormat,
    uppercase: bool,
    json_format: Option<RutFormat>,
    blacklist_enabled: bool,
    dummy_nums: BTreeSet<u32>,
}

impl Default for Globals {
    fn default() -> Self {
        Self {
            default_format: RutFormat::Strict,
            uppercase: true,
            json_format: None,
            blacklist_enabled: false,
            dummy_nums: DEFAULT_DUMMY_NUMS.into_iter().collect(),
        }
    }
}

static GLOBALS: LazyLock<RwLock<Globals>> = LazyLock::new(|| RwLock::new(Globals::default()));

/// Acquires a read guard on the global state, recovering inner data if a prior holder panicked.
fn read_globals() -> RwLockReadGuard<'static, Globals> {
    GLOBALS.read().unwrap_or_else(PoisonError::into_inner)
}

/// Acquires a write guard on the global state, recovering inner data if a prior holder panicked.
fn write_globals() -> RwLockWriteGuard<'static, Globals> {
    GLOBALS.write().unwrap_or_else(PoisonError::into_inner)
}

/// Returns the default string format used by [`crate::Rut::format`] and `Display`.
#[must_use]
pub fn default_format() -> RutFormat {
    read_globals().default_format
}

/// Sets the default string format used by [`crate::Rut::format`] and `Display`.
pub fn set_default_format(format: RutFormat) {
    write_globals().default_format = format;
}

/// Returns whether new [`crate::Rut`] instances uppercase their verification digit (`"K"` vs `"k"`).
#[must_use]
pub fn is_uppercase() -> bool {
    read_globals().uppercase
}

/// Controls whether new [`crate::Rut`] instances uppercase (`true`) or lowercase (`false`) the verification digit.
pub fn set_uppercase(uppercase: bool) {
    write_globals().uppercase = uppercase;
}

/// Returns the optional format override used when serializing a [`crate::Rut`] with Serde.
///
/// Returns `None` when Serde falls back to [`default_format`].
#[must_use]
pub fn json_format() -> Option<RutFormat> {
    read_globals().json_format
}

/// Sets or clears the format override used when serializing a [`crate::Rut`] with Serde.
pub fn set_json_format(format: Option<RutFormat>) {
    write_globals().json_format = format;
}

/// Returns whether validation rules reject RUT numbers in the dummy list, such as `11_111_111`.
#[must_use]
pub fn blacklist_enabled() -> bool {
    read_globals().blacklist_enabled
}

/// Enables or disables rejection of dummy RUT numbers in validation rules.
pub fn set_blacklist_enabled(enabled: bool) {
    write_globals().blacklist_enabled = enabled;
}

/// Returns the active list of blacklisted dummy RUT numbers in ascending order.
#[must_use]
pub fn dummy_nums() -> Vec<u32> {
    read_globals().dummy_nums.iter().copied().collect()
}

/// Replaces the active dummy RUT number list with the numbers produced by `nums`.
pub fn set_dummy_nums(nums: impl IntoIterator<Item = u32>) {
    write_globals().dummy_nums = nums.into_iter().collect();
}

/// Restores the dummy RUT number list to [`DEFAULT_DUMMY_NUMS`].
pub fn reset_dummy_nums() {
    write_globals().dummy_nums = DEFAULT_DUMMY_NUMS.into_iter().collect();
}

/// Returns whether the blacklist is enabled and `num` is in the active dummy list.
#[must_use]
pub fn is_blacklisted(num: u32) -> bool {
    let globals = read_globals();
    globals.blacklist_enabled && globals.dummy_nums.contains(&num)
}

/// Resets all global settings to their initial defaults.
pub fn reset() {
    *write_globals() = Globals::default();
}
