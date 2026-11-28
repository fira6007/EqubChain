mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use solana_signer::Signer;

#[test]
fn test_pt13_cover_missed_flow_and_order() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 601u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64; // Bond == C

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

    // Alice (seat 0) contributes
    let contrib_alice = anchor_lang::solana_program::instruction::Instruction {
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
    h.send_tx(&alice, contrib_alice, &[&alice]).unwrap();

    // Bob (seat 1) and Carol (seat 2) miss contribution
    let r1 = h.get_round(&round1_pda);

    // 1. Cover missed before deadline + grace -> 6016 (GraceNotOver)
    let cover_bob_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CoverMissed {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: bob_mem,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CoverMissed.data(),
    };
    h.warp(10, r1.deadline + 5); // grace is 10s, deadline + 5 is still within grace
    assert_eq!(
        h.send_tx(&organizer, cover_bob_ix.clone(), &[&organizer])
            .unwrap_err(),
        6016
    );

    // Warp past deadline + grace
    h.warp(20, r1.deadline + 15);

    // 2. Try cover Alice (who already paid) -> 6014 (AlreadyPaidThisRound)
    let cover_alice_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CoverMissed {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: alice_mem,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CoverMissed.data(),
    };
    assert_eq!(
        h.send_tx(&organizer, cover_alice_ix, &[&organizer])
            .unwrap_err(),
        6014
    );

    // 3. Out-of-order target: Bob is seat 1, Carol is seat 2. Trying to cover Carol before Bob -> 6029 (OutOfOrderRecovery)
    let cover_carol_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CoverMissed {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: carol_mem,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CoverMissed.data(),
    };
    assert_eq!(
        h.send_tx(&organizer, cover_carol_ix.clone(), &[&organizer])
            .unwrap_err(),
        6029
    );

    // 4. Bob covered in ascending order -> succeeds
    let cu = h.send_tx(&organizer, cover_bob_ix, &[&organizer]).unwrap();
    println!("PT-13 cover_missed CU: {}", cu);

    let bob_state = h.get_member(&bob_mem);
    assert_eq!(bob_state.bond_remaining, 0); // Debited C
    assert_eq!(bob_state.covered_count, 1);
    assert_eq!(bob_state.status, MemberStatus::Active);

    let r1 = h.get_round(&round1_pda);
    assert_eq!(r1.covered_mask, 0b010);
    assert_eq!(r1.collected, 2 * c);
    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.bonds_held, 2 * bond);
    assert_eq!(circle.pot_held, 2 * c);

    // 5. Now Carol can be covered
    h.send_tx(&organizer, cover_carol_ix, &[&organizer])
        .unwrap();
    let r1 = h.get_round(&round1_pda);
    assert_eq!(r1.covered_mask, 0b110);
    assert_eq!(r1.collected, 3 * c);
}

#[test]
fn test_pt14_defaults_and_last_eligible() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();

    let circle_id = 602u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 5_000_000u64; // Bond < C (forfeit scenario)

    // Create circle N=2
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
            max_members: 2,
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
    let (alice_mem, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let (bob_mem, _) = h.member_pda(&circle_pda, &bob.pubkey());

    let alice_tok = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);
    let bob_tok = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);

    for (kp, mem, tok) in [(&alice, alice_mem, alice_tok), (&bob, bob_mem, bob_tok)] {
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
    let contrib_alice = anchor_lang::solana_program::instruction::Instruction {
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
    h.send_tx(&alice, contrib_alice, &[&alice]).unwrap();

    // Bob misses contribution. Warp past grace
    let r1 = h.get_round(&round1_pda);
    h.warp(50, r1.deadline + 20);

    // Cover Bob: Bob has bond (5M) < C (10M).
    // Notice: Bob is NOT the last eligible! Alice and Bob are both eligible.
    // So Bob's 5M is forfeited into the pot, and Bob defaults!
    let cover_bob = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CoverMissed {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            member: bob_mem,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CoverMissed.data(),
    };
    h.send_tx(&organizer, cover_bob, &[&organizer]).unwrap();

    let bob_state = h.get_member(&bob_mem);
    assert_eq!(bob_state.bond_remaining, 0);
    assert_eq!(bob_state.status, MemberStatus::Defaulted);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.defaulted_mask, 0b10); // Bob is seat 1
    assert_eq!(circle.pot_held, c + bond); // Short pot: 10M + 5M = 15M
}
