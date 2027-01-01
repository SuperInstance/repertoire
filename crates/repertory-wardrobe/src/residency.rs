//! Where a costume lives.

/// Where an adapter is right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Residency {
    /// On the GPU, ready to wear.
    Warm,
    /// In the CPU cache, one promotion away.
    Cooling,
    /// Only in the seed bank. It has to be loaded to be worn.
    Cold,
}

impl Residency {
    /// All three, coldest first.
    pub const ALL: [Residency; 3] = [Residency::Cold, Residency::Cooling, Residency::Warm];

    /// The heat of this residency: 1.0 is warm, 0.25 is cold.
    ///
    /// The numbers are a documented choice, not a reading: nothing here has
    /// been measured on the Thor.
    pub fn heat(&self) -> f64 {
        match self {
            Residency::Warm => 1.0,
            Residency::Cooling => 0.5,
            Residency::Cold => 0.25,
        }
    }

    /// The eviction rank: the higher the number, the later it is evicted.
    pub fn rank(&self) -> u8 {
        match self {
            Residency::Cold => 0,
            Residency::Cooling => 1,
            Residency::Warm => 2,
        }
    }

    /// The name, for logs and refusals.
    pub fn name(&self) -> &'static str {
        match self {
            Residency::Warm => "warm",
            Residency::Cooling => "cooling",
            Residency::Cold => "cold",
        }
    }
}
