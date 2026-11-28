use crate::constants::DRAW_DOMAIN;
use anchor_lang::prelude::*;
use sha2::{Digest, Sha256};

pub fn derive_randomness(
    entropy: &[u8; 32],
    circle: &Pubkey,
    round_number: u8,
    eligible: u64,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(DRAW_DOMAIN);
    hasher.update(entropy);
    hasher.update(circle.as_ref());
    hasher.update([round_number]);
    hasher.update(eligible.to_le_bytes());
    hasher.finalize().into()
}

pub fn nth_set_bit(mask: u64, mut k: u32) -> Option<u8> {
    for i in 0..64 {
        if (mask >> i) & 1 == 1 {
            if k == 0 {
                return Some(i as u8);
            }
            k -= 1;
        }
    }
    None
}

pub fn select_winner(eligible: u64, rnd: &[u8; 32]) -> Option<(u8, u32, u32)> {
    let n = eligible.count_ones();
    if n == 0 {
        return None;
    }
    let seed = u64::from_le_bytes(rnd[0..8].try_into().unwrap());
    let k = (seed % (n as u64)) as u32;
    let winner = nth_set_bit(eligible, k)?;
    Some((winner, k, n))
}

pub fn find_entropy(slot_hashes_data: &[u8], commit_slot: u64) -> Option<(u64, [u8; 32])> {
    if slot_hashes_data.len() < 8 {
        return None;
    }
    let num_entries = u64::from_le_bytes(slot_hashes_data[0..8].try_into().ok()?) as usize;
    let mut last_match: Option<(u64, [u8; 32])> = None;

    let available = (slot_hashes_data.len() - 8) / 40;
    let entries_to_check = num_entries.min(available);

    for i in 0..entries_to_check {
        let offset = 8 + i * 40;
        let slot = u64::from_le_bytes(slot_hashes_data[offset..offset + 8].try_into().ok()?);
        if slot >= commit_slot {
            let mut hash = [0u8; 32];
            hash.copy_from_slice(&slot_hashes_data[offset + 8..offset + 40]);
            last_match = Some((slot, hash));
        } else {
            // Ordered newest first (descending slots). Once slot < commit_slot, all subsequent entries are also smaller.
            break;
        }
    }

    last_match
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_golden_vectors() {
        // V1
        let v1_entropy =
            hex::decode("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f")
                .unwrap();
        let mut v1_entropy_arr = [0u8; 32];
        v1_entropy_arr.copy_from_slice(&v1_entropy);
        let v1_circle = Pubkey::new_from_array([0x11; 32]);
        let v1_rnd = derive_randomness(&v1_entropy_arr, &v1_circle, 1, 0x3ff);
        assert_eq!(
            hex::encode(v1_rnd),
            "f5b923a74b4497e74468d44f19734213711fa73972120a308b5bf3beb4553531"
        );
        let (winner, k, n) = select_winner(0x3ff, &v1_rnd).unwrap();
        assert_eq!(n, 10);
        assert_eq!(k, 7);
        assert_eq!(winner, 7);

        // V2
        let v2_rnd = derive_randomness(&v1_entropy_arr, &v1_circle, 2, 0x3fe);
        assert_eq!(
            hex::encode(v2_rnd),
            "a33c1965bb4215f86dd3e1d020c81c1feb7b3309392e5440d3cdbdacd24302aa"
        );
        let (winner, k, n) = select_winner(0x3fe, &v2_rnd).unwrap();
        assert_eq!(n, 9);
        assert_eq!(k, 4);
        assert_eq!(winner, 5);

        // V3
        let v3_entropy = [0xab; 32];
        let v3_circle = Pubkey::new_from_array([0x22; 32]);
        let v3_rnd = derive_randomness(&v3_entropy, &v3_circle, 5, 0x294);
        assert_eq!(
            hex::encode(v3_rnd),
            "87b18c65245cbc4dab6848f9e4597f9077a86236600ed3422c351c16786ab7a2"
        );
        let (winner, k, n) = select_winner(0x294, &v3_rnd).unwrap();
        assert_eq!(n, 4);
        assert_eq!(k, 3);
        assert_eq!(winner, 9);

        // V4
        let v4_rnd = derive_randomness(&v1_entropy_arr, &v1_circle, 10, 0x80);
        assert_eq!(
            hex::encode(v4_rnd),
            "da574d5877a8d27e28165aea85d2b781efd61f97db26a45bf818f7212be9ad0f"
        );
        let (winner, k, n) = select_winner(0x80, &v4_rnd).unwrap();
        assert_eq!(n, 1);
        assert_eq!(k, 0);
        assert_eq!(winner, 7);

        // V5
        let v5_entropy = [0xff; 32];
        let v5_circle = Pubkey::new_from_array([0x33; 32]);
        let v5_rnd = derive_randomness(&v5_entropy, &v5_circle, 3, 0x80000001);
        assert_eq!(
            hex::encode(v5_rnd),
            "df88b6a00202f371de70bccaa1ad5f75045a7d9ebc0132af740277cb80f1e353"
        );
        let (winner, k, n) = select_winner(0x80000001, &v5_rnd).unwrap();
        assert_eq!(n, 2);
        assert_eq!(k, 1);
        assert_eq!(winner, 31);

        // V6
        let v6_entropy: Vec<u8> = (0x20..=0x3f).collect();
        let mut v6_entropy_arr = [0u8; 32];
        v6_entropy_arr.copy_from_slice(&v6_entropy);
        let v6_circle = Pubkey::new_from_array([0x44; 32]);
        let v6_rnd = derive_randomness(&v6_entropy_arr, &v6_circle, 7, 0xffffffff);
        assert_eq!(
            hex::encode(v6_rnd),
            "610636e03c947342249a07f6f0b45bf9040975e8a6b544d6c63ac50331421711"
        );
        let (winner, k, n) = select_winner(0xffffffff, &v6_rnd).unwrap();
        assert_eq!(n, 32);
        assert_eq!(k, 1);
        assert_eq!(winner, 1);
    }

    #[test]
    fn test_nth_set_bit() {
        let mask = 0b10110110u64; // bits 1, 2, 4, 5, 7
        assert_eq!(nth_set_bit(mask, 0), Some(1));
        assert_eq!(nth_set_bit(mask, 1), Some(2));
        assert_eq!(nth_set_bit(mask, 2), Some(4));
        assert_eq!(nth_set_bit(mask, 3), Some(5));
        assert_eq!(nth_set_bit(mask, 4), Some(7));
        assert_eq!(nth_set_bit(mask, 5), None);
        assert_eq!(nth_set_bit(0, 0), None);
    }
}
