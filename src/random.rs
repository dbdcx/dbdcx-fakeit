//! The random state of an evaluator.
//!
//! fakeit draws from one generator per instance, that of simplerand, a linear congruential generator that seeds itself
//! from the clock. Instances that start in the same tick would generate the same rows, and evaluators on one instance
//! would share it. So every evaluator has a state of its own, from the entropy of the host, and simplerand gets it for
//! each batch.

use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};

/// The modulus of simplerand: a larger seed would overflow its first step.
const SIMPLERAND_MODULUS: u128 = 1 << 63;

pub struct Random {
    /// For what fakeit does not generate: the booleans
    pub rng: StdRng,
    /// The state of simplerand between batches
    seed: u128,
}

impl Random {
    /// A state from the entropy of the host: WASI's random, which browsers take from crypto.getRandomValues.
    pub fn new() -> Self {
        Self::from_rng(StdRng::from_os_rng())
    }

    /// The same state for the same seed, for tests.
    #[cfg(test)]
    pub fn seeded(seed: u64) -> Self {
        Self::from_rng(StdRng::seed_from_u64(seed))
    }

    fn from_rng(mut rng: StdRng) -> Self {
        let seed = u128::from(rng.next_u64()) % SIMPLERAND_MODULUS;
        Self { rng, seed }
    }

    /// Runs `generate` with simplerand on this state. It must not wait for the host: other evaluators of the instance
    /// would run on simplerand in between.
    pub fn with<T>(&mut self, generate: impl FnOnce(&mut StdRng) -> T) -> T {
        simplerand::set_seed::<i64>(self.seed);
        let values = generate(&mut self.rng);
        self.seed = simplerand::seed::<i64>();
        values
    }
}
