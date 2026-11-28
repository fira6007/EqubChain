mod common;

use anchor_lang::{prelude::*, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use solana_signer::Signer;

#[test]
fn test_pt01_create_circle_valid() {
    let mut h = TestHarness::new();
    let circle_id = 101u64;
    let (circle_pda, bump) = h.circle_pda(&h.organizer.pubkey(), circle_id);
    let (vault_pda, vault_bump) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let grace = 20;
    let c = 10_000_000u64;
    let bond = 10_000_000u64;
    let metadata_hash = [0xabu8; 32];

    let ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CreateCircle {
            organizer: h.organizer.pubkey(),
            circle: circle_pda,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
            system_program: anchor_lang::solana_program::system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CreateCircle {
            circle_id,
            max_members: 3,
            contribution: c,
            bond,
            period_secs: period,
            grace_secs: grace,
            draw_mode: DrawMode::Lottery,
            join_mode: JoinMode::Open,
            metadata_hash,
        }
        .data(),
    };

    let organizer = h.organizer.insecure_clone();
    let cu = h
        .send_tx(&organizer, ix, &[&organizer])
        .expect("create_circle should succeed");
    println!("PT-01 create_circle CU consumed: {}", cu);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.version, 1);
    assert_eq!(circle.bump, bump);
    assert_eq!(circle.vault_bump, vault_bump);
    assert_eq!(circle.organizer, h.organizer.pubkey());
    assert_eq!(circle.circle_id, circle_id);
    assert_eq!(circle.mint, h.mint.pubkey());
    assert_eq!(circle.vault, vault_pda);
    assert_eq!(circle.max_members, 3);
    assert_eq!(circle.contribution, c);
    assert_eq!(circle.bond, bond);
    assert_eq!(circle.period_secs, period);
    assert_eq!(circle.grace_secs, grace);
    assert_eq!(circle.draw_mode, DrawMode::Lottery);
    assert_eq!(circle.join_mode, JoinMode::Open);
    assert_eq!(circle.status, CircleStatus::Forming);
    assert_eq!(circle.current_round, 0);
    assert_eq!(circle.joined_mask, 0);
    assert_eq!(circle.won_mask, 0);
    assert_eq!(circle.defaulted_mask, 0);
    assert_eq!(circle.bonds_held, 0);
    assert_eq!(circle.pot_held, 0);
    assert_eq!(circle.metadata_hash, metadata_hash);
}

#[test]
fn test_pt02_create_circle_validation_matrix() {
    let mut h = TestHarness::new();
    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };

    let test_case = |h: &mut TestHarness,
                     id: u64,
                     n: u8,
                     c: u64,
                     bond: u64,
                     p: u32,
                     g: u32|
     -> std::result::Result<u64, u32> {
        let (circle_pda, _) = h.circle_pda(&h.organizer.pubkey(), id);
        let (vault_pda, _) = h.vault_pda(&circle_pda);
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::CreateCircle {
                organizer: h.organizer.pubkey(),
                circle: circle_pda,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                token_program: spl_token::ID,
                system_program: anchor_lang::solana_program::system_program::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::CreateCircle {
                circle_id: id,
                max_members: n,
                contribution: c,
                bond,
                period_secs: p,
                grace_secs: g,
                draw_mode: DrawMode::Lottery,
                join_mode: JoinMode::Open,
                metadata_hash: [0u8; 32],
            }
            .data(),
        };
        let organizer = h.organizer.insecure_clone();
        h.send_tx(&organizer, ix, &[&organizer])
    };

    // N = 1 -> 6000
    assert_eq!(
        test_case(&mut h, 1, 1, 10, 10, period, 10).unwrap_err(),
        6000
    );
    // N = 33 -> 6000
    assert_eq!(
        test_case(&mut h, 2, 33, 10, 10, period, 10).unwrap_err(),
        6000
    );
    // C = 0 -> 6001
    assert_eq!(test_case(&mut h, 3, 3, 0, 0, period, 10).unwrap_err(), 6001);

    // Period checks
    #[cfg(not(feature = "demo"))]
    {
        // 3600 (1 hour) is not WEEK_SECS or MONTH_SECS -> 6002
        assert_eq!(test_case(&mut h, 4, 3, 10, 10, 3600, 10).unwrap_err(), 6002);
    }
    #[cfg(feature = "demo")]
    {
        // 29 < DEMO_MIN_PERIOD_SECS (30) -> 6002
        assert_eq!(test_case(&mut h, 4, 3, 10, 10, 29, 10).unwrap_err(), 6002);
        // 30 should pass period check (grace <= 30)
        let (circle_pda, _) = h.circle_pda(&h.organizer.pubkey(), 40);
        let (vault_pda, _) = h.vault_pda(&circle_pda);
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::CreateCircle {
                organizer: h.organizer.pubkey(),
                circle: circle_pda,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                token_program: spl_token::ID,
                system_program: anchor_lang::solana_program::system_program::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::CreateCircle {
                circle_id: 40,
                max_members: 3,
                contribution: 10,
                bond: 10,
                period_secs: 30,
                grace_secs: 10,
                draw_mode: DrawMode::Lottery,
                join_mode: JoinMode::Open,
                metadata_hash: [0u8; 32],
            }
            .data(),
        };
        let organizer = h.organizer.insecure_clone();
        assert!(h.send_tx(&organizer, ix, &[&organizer]).is_ok());
    }

    // grace > period -> 6003
    assert_eq!(
        test_case(&mut h, 5, 3, 10, 10, period, period + 1).unwrap_err(),
        6003
    );

    // bond > N * C (3 * 10 = 30; bond = 31) -> 6004
    assert_eq!(
        test_case(&mut h, 6, 3, 10, 31, period, 10).unwrap_err(),
        6004
    );

    // N * C overflow -> 6005
    assert_eq!(
        test_case(&mut h, 7, 3, u64::MAX / 2 + 1, 10, period, 10).unwrap_err(),
        6005
    );
}
