//! Random RUT generation with category windows and uniqueness controls.

use std::collections::HashSet;

use crate::rut::Rut;

/// Errors returned by [`Generator::make`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GeneratorError {
    /// Unique generation requested more iterations than the configured window allows.
    #[error("The set {iterations} iterations exceeds the possible {possible} iterations.")]
    IterationsExceedRange {
        /// Number of RUTs requested with [`Generator::with_iterations`].
        iterations: usize,
        /// Count of numbers the window allows (`max - min`).
        possible: u32,
    },
}

/// A fluent, immutable builder for generating random Chilean RUTs.
///
/// Each builder method returns an updated [`Generator`] without mutating the original. By default,
/// [`Generator::default`] produces 15 RUTs across [`Rut::MIN`]..=[`Rut::MAX`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Generator {
    iterations: usize,
    min: u32,
    max: u32,
    unique: bool,
}

impl Default for Generator {
    /// Creates a generator making 15 RUTs over [`Rut::MIN`]..=[`Rut::MAX`].
    fn default() -> Self {
        Self {
            iterations: 15,
            min: Rut::MIN,
            max: Rut::MAX,
            unique: false,
        }
    }
}

impl Generator {
    /// Requires [`Self::make`] to return RUTs with no repeated base number.
    ///
    /// Fails with [`GeneratorError::IterationsExceedRange`] when the window holds fewer numbers
    /// than the configured iterations.
    #[must_use]
    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    /// Sets how many RUTs [`Self::make`] returns.
    ///
    /// Passing `0` makes [`Self::make`] return an empty `Vec`.
    #[must_use]
    pub fn with_iterations(mut self, iterations: usize) -> Self {
        self.iterations = iterations;
        self
    }

    /// Restricts generation to person RUTs (`100_000..46_000_000`).
    #[must_use]
    pub fn as_people(self) -> Self {
        self.between(Rut::MIN as i64, (Rut::INVESTOR_BASE - 1) as i64)
    }

    /// Restricts generation to investor RUTs (`46_000_000..47_000_000`).
    #[must_use]
    pub fn as_investors(self) -> Self {
        self.between(
            Rut::INVESTOR_BASE as i64,
            (Rut::INVESTMENT_COMPANY_BASE - 1) as i64,
        )
    }

    /// Restricts generation to investment company RUTs (`47_000_000..48_000_000`).
    #[must_use]
    pub fn as_investment_companies(self) -> Self {
        self.between(
            Rut::INVESTMENT_COMPANY_BASE as i64,
            (Rut::CONTINGENCY_BASE - 1) as i64,
        )
    }

    /// Restricts generation to contingency RUTs (`48_000_000..60_000_000`).
    #[must_use]
    pub fn as_contingency(self) -> Self {
        self.between(Rut::CONTINGENCY_BASE as i64, (Rut::COMPANY_BASE - 1) as i64)
    }

    /// Restricts generation to company RUTs (`60_000_000..100_000_000`).
    #[must_use]
    pub fn as_companies(self) -> Self {
        self.between(Rut::COMPANY_BASE as i64, (Rut::TEMPORAL_BASE - 1) as i64)
    }

    /// Restricts generation to temporal RUTs (`100_000_000..=200_000_000`).
    #[must_use]
    pub fn as_temporal(self) -> Self {
        self.between(Rut::TEMPORAL_BASE as i64, Rut::MAX as i64)
    }

    /// Restricts generation to permanent RUTs (`100_000..100_000_000`).
    #[must_use]
    pub fn as_definitive(self) -> Self {
        self.between(Rut::MIN as i64, (Rut::TEMPORAL_BASE - 1) as i64)
    }

    /// Restricts generation to the full valid range (`100_000..=200_000_000`).
    #[must_use]
    pub fn as_anything(self) -> Self {
        self.between(Rut::MIN as i64, Rut::MAX as i64)
    }

    /// Restricts generation to the inclusive `min..=max` number window.
    ///
    /// Clamps `min` to `0..=u32::MAX` and `max` to `min..=u32::MAX` because [`Rut::num`] is `u32`.
    #[must_use]
    pub fn between(mut self, min: i64, max: i64) -> Self {
        // Mirror PHP's draw-time clamps here so every later draw uses a valid range.
        self.min = min.clamp(0, u32::MAX as i64) as u32;
        self.max = max.clamp(self.min as i64, u32::MAX as i64) as u32;
        self
    }

    /// Generates one random [`Rut`] in the configured window.
    ///
    /// Ignores the configured iteration count and never fails.
    #[must_use]
    pub fn make_one(&self) -> Rut {
        Rut::from_num(rand::random_range(self.min..=self.max))
    }

    /// Generates the configured number of random RUTs.
    ///
    /// Returns [`GeneratorError::IterationsExceedRange`] when [`Self::unique`] is active and
    /// `iterations` exceeds `max - min`.
    pub fn make(&self) -> Result<Vec<Rut>, GeneratorError> {
        let possible = self.max - self.min;

        // Compare in `usize` so iteration counts above `u32::MAX` cannot truncate the check.
        if self.unique && (possible as usize) < self.iterations {
            return Err(GeneratorError::IterationsExceedRange {
                iterations: self.iterations,
                possible,
            });
        }

        let mut ruts = Vec::with_capacity(self.iterations);

        if self.unique {
            // Rejection sampling over a set gives O(1) dedup, like the PHP keyed results array.
            let mut seen = HashSet::with_capacity(self.iterations);

            while ruts.len() < self.iterations {
                let num = rand::random_range(self.min..=self.max);

                if seen.insert(num) {
                    ruts.push(Rut::from_num(num));
                }
            }
        } else {
            for _ in 0..self.iterations {
                ruts.push(self.make_one());
            }
        }

        Ok(ruts)
    }
}
