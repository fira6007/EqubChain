mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use solana_signer::Signer;

#[test]
fn test_pt05_activate_circle() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 301u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

    // Create circle N=3
    let create_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CreateCircle {
            organizer: organizer.pubkey(),
            circle: circle_pda,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CreateCircle {
            circle_id,
            max_members: 3,
            contribution: c,
            bond,
            period_secs: period,
            grace_secs: 10,
            draw_mode: DrawMode::Lottery,
            join_mode: JoinMode::Open,
            metadata_hash: [0u8; 32],
        }
        .data(),
    };
    h.send_tx(&organizer, create_ix, &[&organizer]).unwrap();

    let (round1_pda, _) = h.round_pda(&circle_pda, 1);

    // Try activate before full -> 6012
    let activate_early_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::ActivateCircle {
            payer: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::ActivateCircle.data(),
    };
    assert_eq!(
        h.send_tx(&organizer, activate_early_ix.clone(), &[&organizer])
            .unwrap_err(),
        6012
    );

    // Alice and Bob join (2/3)
    for (wallet, kp) in [(&alice, &alice), (&bob, &bob)] {
        let (mem_pda, _) = h.member_pda(&circle_pda, &wallet.pubkey());
        let tok = h.create_token_account(wallet.pubkey(), h.mint.pubkey(), 50_000_000);
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::JoinCircle {
                wallet: wallet.pubkey(),
                circle: circle_pda,
                member: mem_pda,
                member_token: tok,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                invite: None,
                token_program: spl_token::ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::JoinCircle.data(),
        };
        h.send_tx(kp, ix, &[kp]).unwrap();
    }
    // Still not full (2/3) -> 6012
    assert_eq!(
        h.send_tx(&organizer, activate_early_ix.clone(), &[&organizer])
            .unwrap_err(),
        6012
    );

    // Carol joins (3/3)
    let (carol_mem, _) = h.member_pda(&circle_pda, &carol.pubkey());
    let carol_tok = h.create_token_account(carol.pubkey(), h.mint.pubkey(), 50_000_000);
    let join_carol = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: carol.pubkey(),
            circle: circle_pda,
            member: carol_mem,
            member_token: carol_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    h.send_tx(&carol, join_carol, &[&carol]).unwrap();

    // Now activate succeeds
    let cu = h
        .send_tx(&organizer, activate_early_ix, &[&organizer])
        .unwrap();
    println!("PT-05 activate_circle CU: {}", cu);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.status, CircleStatus::Active);
    assert_eq!(circle.current_round, 1);

    let round1 = h.get_round(&round1_pda);
    assert_eq!(round1.number, 1);
    assert_eq!(round1.circle, circle_pda);
    assert_eq!(round1.status, RoundStatus::Collecting);
    assert_eq!(round1.expected_mask, 0b111);
    assert_eq!(round1.paid_mask, 0);
    assert_eq!(round1.covered_mask, 0);
    assert_eq!(round1.collected, 0);
    assert_eq!(round1.pot, 0);
    assert_eq!(round1.winner_index, NO_WINNER);
}

#[test]
fn test_pt06_contribute_flow_and_matrix() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();
    let stranger = h.stranger();

    let circle_id = 302u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

    // Create circle N=3
    let create_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CreateCircle {
            organizer: organizer.pubkey(),
            circle: circle_pda,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CreateCircle {
            circle_id,
            max_members: 3,
            contribution: c,
            bond,
            period_secs: period,
            grace_secs: 10,
            draw_mode: DrawMode::Lottery,
            join_mode: JoinMode::Open,
            metadata_hash: [0u8; 32],
        }
        .data(),
    };
    h.send_tx(&organizer, create_ix, &[&organizer]).unwrap();

    let (round1_pda, _) = h.round_pda(&circle_pda, 1);
    let (alice_mem, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let alice_tok = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);

    // Contribute before round 1 initialized -> 3012 (AccountNotInitialized)
    let contribute_early_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Contribute {
            wallet: alice.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: alice_mem,
            member_token: alice_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Contribute.data(),
    };
    assert_eq!(
        h.send_tx(&alice, contribute_early_ix.clone(), &[&alice])
            .unwrap_err(),
        3012
    );

    // All join and activate
    let bob_tok = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);
    let carol_tok = h.create_token_account(carol.pubkey(), h.mint.pubkey(), 50_000_000);
    let (bob_mem, _) = h.member_pda(&circle_pda, &bob.pubkey());
    let (carol_mem, _) = h.member_pda(&circle_pda, &carol.pubkey());

    for (kp, mem, tok) in [
        (&alice, alice_mem, alice_tok),
        (&bob, bob_mem, bob_tok),
        (&carol, carol_mem, carol_tok),
    ] {
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::JoinCircle {
                wallet: kp.pubkey(),
                circle: circle_pda,
                member: mem,
                member_token: tok,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                invite: None,
                token_program: spl_token::ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::JoinCircle.data(),
        };
        h.send_tx(kp, ix, &[kp]).unwrap();
    }

    let activate_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::ActivateCircle {
            payer: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::ActivateCircle.data(),
    };
    h.send_tx(&organizer, activate_ix, &[&organizer]).unwrap();

    // Alice contributes
    let cu = h
        .send_tx(&alice, contribute_early_ix.clone(), &[&alice])
        .unwrap();
    println!("PT-06 contribute CU: {}", cu);

    let round1 = h.get_round(&round1_pda);
    assert_eq!(round1.paid_mask, 0b001);
    assert_eq!(round1.collected, c);
    assert_eq!(round1.pot, 0); // pot is 0 until payout (FR-PAY-01)
    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.pot_held, c);

    // Second contribution by Alice -> 6014
    assert_eq!(
        h.send_tx(&alice, contribute_early_ix.clone(), &[&alice])
            .unwrap_err(),
        6014
    );

    // Stranger contributes with non-member PDA -> fails constraint/seeds
    let stranger_tok = h.create_token_account(stranger.pubkey(), h.mint.pubkey(), 50_000_000);
    let (stranger_mem, _) = h.member_pda(&circle_pda, &stranger.pubkey());
    let stranger_contrib_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Contribute {
            wallet: stranger.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: stranger_mem,
            member_token: stranger_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Contribute.data(),
    };
    assert!(h
        .send_tx(&stranger, stranger_contrib_ix, &[&stranger])
        .is_err());

    // Uninitialized round account -> 3012
    let (fake_round_pda, _) = h.round_pda(&circle_pda, 2);
    let contribute_wrong_round = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Contribute {
            wallet: bob.pubkey(),
            circle: circle_pda,
            round: fake_round_pda,
            member: bob_mem,
            member_token: bob_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Contribute.data(),
    };
    assert_eq!(
        h.send_tx(&bob, contribute_wrong_round, &[&bob])
            .unwrap_err(),
        3012
    );

    // Bob contributes after deadline -> late_count increments
    let round_before = h.get_round(&round1_pda);
    h.warp(100, round_before.deadline + 1);

    let contribute_bob = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Contribute {
            wallet: bob.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: bob_mem,
            member_token: bob_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Contribute.data(),
    };
    h.send_tx(&bob, contribute_bob, &[&bob]).unwrap();

    let bob_mem_state = h.get_member(&bob_mem);
    assert_eq!(bob_mem_state.late_count, 1);
    assert_eq!(bob_mem_state.contributions_paid, 1);
}

#[test]
fn test_pt18_open_next_round_timing() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 303u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 0u64; // Rotation with B=0

    // Create circle Rotation
    let create_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CreateCircle {
            organizer: organizer.pubkey(),
            circle: circle_pda,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CreateCircle {
            circle_id,
            max_members: 3,
            contribution: c,
            bond,
            period_secs: period,
            grace_secs: 10,
            draw_mode: DrawMode::Rotation,
            join_mode: JoinMode::Open,
            metadata_hash: [0u8; 32],
        }
        .data(),
    };
    h.send_tx(&organizer, create_ix, &[&organizer]).unwrap();

    let (round1_pda, _) = h.round_pda(&circle_pda, 1);
    let (round2_pda, _) = h.round_pda(&circle_pda, 2);

    let (alice_mem, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let (bob_mem, _) = h.member_pda(&circle_pda, &bob.pubkey());
    let (carol_mem, _) = h.member_pda(&circle_pda, &carol.pubkey());

    let alice_tok = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);
    let bob_tok = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);
    let carol_tok = h.create_token_account(carol.pubkey(), h.mint.pubkey(), 50_000_000);

    for (kp, mem, tok) in [
        (&alice, alice_mem, alice_tok),
        (&bob, bob_mem, bob_tok),
        (&carol, carol_mem, carol_tok),
    ] {
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::JoinCircle {
                wallet: kp.pubkey(),
                circle: circle_pda,
                member: mem,
                member_token: tok,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                invite: None,
                token_program: spl_token::ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::JoinCircle.data(),
        };
        h.send_tx(kp, ix, &[kp]).unwrap();
    }

    let activate_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::ActivateCircle {
            payer: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::ActivateCircle.data(),
    };
    h.send_tx(&organizer, activate_ix, &[&organizer]).unwrap();

    // 1. Try open next round before payout -> 6025
    let open_next_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::OpenNextRound {
            payer: organizer.pubkey(),
            circle: circle_pda,
            prev_round: round1_pda,
            next_round: round2_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::OpenNextRound.data(),
    };
    assert_eq!(
        h.send_tx(&organizer, open_next_ix.clone(), &[&organizer])
            .unwrap_err(),
        6025
    );

    // Contribute all 3
    for (kp, mem, tok) in [
        (&alice, alice_mem, alice_tok),
        (&bob, bob_mem, bob_tok),
        (&carol, carol_mem, carol_tok),
    ] {
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::Contribute {
                wallet: kp.pubkey(),
                circle: circle_pda,
                round: round1_pda,
                member: mem,
                member_token: tok,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                token_program: spl_token::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::Contribute.data(),
        };
        h.send_tx(kp, ix, &[kp]).unwrap();
    }

    // Request draw (Rotation immediately draws seat 0 = Alice)
    let req_draw_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::RequestDraw {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
        }
        .to_account_metas(None),
        data: equbchain::instruction::RequestDraw.data(),
    };
    h.send_tx(&organizer, req_draw_ix, &[&organizer]).unwrap();

    // Still before payout -> 6025
    assert_eq!(
        h.send_tx(&organizer, open_next_ix.clone(), &[&organizer])
            .unwrap_err(),
        6025
    );

    // Payout round 1 to Alice
    let payout_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Payout {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            winner_member: alice_mem,
            vault: vault_pda,
            destination: alice_tok,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Payout.data(),
    };
    h.send_tx(&organizer, payout_ix, &[&organizer]).unwrap();

    // 2. Try open next round before prev_round.deadline -> 6026
    assert_eq!(
        h.send_tx(&organizer, open_next_ix.clone(), &[&organizer])
            .unwrap_err(),
        6026
    );

    // Warp past deadline
    let r1 = h.get_round(&round1_pda);
    h.warp(200, r1.deadline + 1);

    // 3. Open next round succeeds
    let cu = h.send_tx(&organizer, open_next_ix, &[&organizer]).unwrap();
    println!("PT-18 open_next_round CU: {}", cu);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.current_round, 2);
    let r2 = h.get_round(&round2_pda);
    assert_eq!(r2.number, 2);
    assert_eq!(r2.status, RoundStatus::Collecting);

    // Stale round 1 passed to contribute when circle is on round 2 -> 6028
    let contribute_stale_round = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Contribute {
            wallet: alice.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: alice_mem,
            member_token: alice_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Contribute.data(),
    };
    assert_eq!(
        h.send_tx(&alice, contribute_stale_round, &[&alice])
            .unwrap_err(),
        6028
    );
}
