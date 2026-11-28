use crate::state::{Circle, Round};

#[inline(always)]
pub fn bit(i: u8) -> u64 {
    1u64 << (i as u64)
}

#[inline(always)]
pub fn has_bit(mask: u64, i: u8) -> bool {
    (mask & bit(i)) != 0
}

#[inline(always)]
pub fn full_mask(n: u8) -> u64 {
    if n >= 64 {
        u64::MAX
    } else {
        (1u64 << (n as u64)) - 1
    }
}

#[inline(always)]
pub fn lowest_set_bit(mask: u64) -> Option<u8> {
    if mask == 0 {
        None
    } else {
        Some(mask.trailing_zeros() as u8)
    }
}

pub fn round_is_ready(round: &Round, circle: &Circle) -> bool {
    let resolved = round.paid_mask | round.covered_mask | circle.defaulted_mask;
    (round.expected_mask & !resolved) == 0
}
