//! Dificultatea purtată de sămânță: biții 56–59 (0 = jocul obișnuit, 15 = cel mai greu).
//! Nivelul 0 lasă sămânța neschimbată, deci dovezile vechi se reiau identic. Harta fractală folosește doar biții 0–40.

const SHIFT: u32 = 56;
const MASK: u64 = 0xF << SHIFT;
/// Nivelul cel mai greu.
pub const MAX: u8 = 15;

/// Nivelul purtat de o sămânță.
pub fn of(seed: u64) -> u8 {
    ((seed & MASK) >> SHIFT) as u8
}

/// Sămânța fără nivel.
pub fn base(seed: u64) -> u64 {
    seed & !MASK
}

/// Aceeași sămânță, cu nivelul dat (peste `MAX` se taie la `MAX`).
pub fn with(seed: u64, level: u8) -> u64 {
    base(seed) | (u64::from(level.min(MAX)) << SHIFT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_zero_leaves_the_seed_alone() {
        assert_eq!(with(12345, 0), 12345);
        assert_eq!(of(12345), 0);
    }

    #[test]
    fn level_round_trips_and_clamps() {
        for l in 0..=MAX {
            assert_eq!(of(with(777, l)), l);
            assert_eq!(base(with(777, l)), 777);
        }
        assert_eq!(of(with(1, 200)), MAX);
    }
}
