mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use sha2::{Digest, Sha256};
use solana_signer::Signer;

#[test]
fn test_pt20_measure_compute_units_and_assert_budgets() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();

    let circle_id = 901u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

    // 1. measure create_circle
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
            draw_mode: DrawMode::Lottery,
            join_mode: JoinMode::Open,
            metadata_hash: [0u8; 32],
        }
        .data(),
    };
    let cu_create = h.send_tx(&organizer, create_ix, &[&organizer]).unwrap();
    println!("MEASURED CU create_circle: {} (target <= 70000)", cu_create);
    assert!(
        cu_create <= 70_000,
        "create_circle exceeded budget: {}",
        cu_create
    );

    let (alice_mem, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let alice_tok = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);

    // 2. measure join_circle
    let join_alice_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_mem,
            member_token: alice_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    let cu_join = h.send_tx(&alice, join_alice_ix, &[&alice]).unwrap();
    println!("MEASURED CU join_circle: {} (target <= 70000)", cu_join);
    assert!(
        cu_join <= 70_000,
        "join_circle exceeded budget: {}",
        cu_join
    );

    // 3. measure leave_circle
    let leave_alice_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::LeaveCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_mem,
            member_token: alice_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::LeaveCircle.data(),
    };
    let cu_leave = h.send_tx(&alice, leave_alice_ix, &[&alice]).unwrap();
    println!("MEASURED CU leave_circle: {} (target <= 50000)", cu_leave);
    assert!(
        cu_leave <= 50_000,
        "leave_circle exceeded budget: {}",
        cu_leave
    );

    // Rejoin Alice & Bob
    let join_alice_again = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_mem,
            member_token: alice_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    h.send_tx(&alice, join_alice_again, &[&alice]).unwrap();

    let (bob_mem, _) = h.member_pda(&circle_pda, &bob.pubkey());
    let bob_tok = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);
    let join_bob_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: bob.pubkey(),
            circle: circle_pda,
            member: bob_mem,
            member_token: bob_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    h.send_tx(&bob, join_bob_ix, &[&bob]).unwrap();

    let (round1_pda, _) = h.round_pda(&circle_pda, 1);
    let (round2_pda, _) = h.round_pda(&circle_pda, 2);

    // 4. measure activate_circle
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
    let cu_activate = h.send_tx(&organizer, activate_ix, &[&organizer]).unwrap();
    println!(
        "MEASURED CU activate_circle: {} (target <= 40000)",
        cu_activate
    );
    assert!(
        cu_activate <= 40_000,
        "activate_circle exceeded budget: {}",
        cu_activate
    );

    // 5. measure contribute
    let contrib_alice_ix = anchor_lang::solana_program::instruction::Instruction {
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
    let cu_contribute = h.send_tx(&alice, contrib_alice_ix, &[&alice]).unwrap();
    println!(
        "MEASURED CU contribute: {} (target <= 50000)",
        cu_contribute
    );
    assert!(
        cu_contribute <= 50_000,
        "contribute exceeded budget: {}",
        cu_contribute
    );

    // Bob misses -> warp past grace
    let r1 = h.get_round(&round1_pda);
    h.warp(10, r1.deadline + 15);

    // 6. measure cover_missed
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
    let cu_cover = h.send_tx(&organizer, cover_bob_ix, &[&organizer]).unwrap();
    println!("MEASURED CU cover_missed: {} (target <= 20000)", cu_cover);
    assert!(
        cu_cover <= 20_000,
        "cover_missed exceeded budget: {}",
        cu_cover
    );

    // 7. measure request_draw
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
    let cu_request = h.send_tx(&organizer, req_draw_ix, &[&organizer]).unwrap();
    println!("MEASURED CU request_draw: {} (target <= 25000)", cu_request);
    assert!(
        cu_request <= 25_000,
        "request_draw exceeded budget: {}",
        cu_request
    );

    // 8. measure settle_draw
    let r1 = h.get_round(&round1_pda);
    let commit_slot = r1.commit_slot;
    let mut hasher = Sha256::new();
    hasher.update(commit_slot.to_le_bytes());
    let dummy_hash: [u8; 32] = hasher.finalize().into();
    h.set_slot_hashes(&[(commit_slot, dummy_hash)]);
    h.warp(commit_slot + 1, 1_000_100);

    let settle_draw_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::SettleDraw {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            slot_hashes: equbchain::instructions::settle_draw::SYSVAR_SLOT_HASHES,
        }
        .to_account_metas(None),
        data: equbchain::instruction::SettleDraw.data(),
    };
    let cu_settle = h
        .send_tx(&organizer, settle_draw_ix, &[&organizer])
        .unwrap();
    println!("MEASURED CU settle_draw: {} (target <= 40000)", cu_settle);
    assert!(
        cu_settle <= 40_000,
        "settle_draw exceeded budget: {}",
        cu_settle
    );

    // 9. measure payout
    let r1 = h.get_round(&round1_pda);
    let (winner_mem, winner_tok) = if r1.winner_index == 0 {
        (alice_mem, alice_tok)
    } else {
        (bob_mem, bob_tok)
    };
    let payout_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Payout {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            winner_member: winner_mem,
            vault: vault_pda,
            destination: winner_tok,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Payout.data(),
    };
    let cu_payout = h.send_tx(&organizer, payout_ix, &[&organizer]).unwrap();
    println!("MEASURED CU payout: {} (target <= 50000)", cu_payout);
    assert!(cu_payout <= 50_000, "payout exceeded budget: {}", cu_payout);

    // 10. measure open_next_round
    let r1 = h.get_round(&round1_pda);
    h.warp(commit_slot + 10, r1.deadline + 20);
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
    let cu_open = h.send_tx(&organizer, open_next_ix, &[&organizer]).unwrap();
    println!("MEASURED CU open_next_round: {} (target <= 40000)", cu_open);
    assert!(
        cu_open <= 40_000,
        "open_next_round exceeded budget: {}",
        cu_open
    );

    // Complete round 2
    let contrib_alice_r2 = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Contribute {
            wallet: alice.pubkey(),
            circle: circle_pda,
            round: round2_pda,
            member: alice_mem,
            member_token: alice_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Contribute.data(),
    };
    h.send_tx(&alice, contrib_alice_r2, &[&alice]).unwrap();

    let r2 = h.get_round(&round2_pda);
    h.warp(commit_slot + 30, r2.deadline + 20);
    let cover_bob_r2 = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CoverMissed {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round2_pda,
            member: bob_mem,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CoverMissed.data(),
    };
    h.send_tx(&organizer, cover_bob_r2, &[&organizer]).unwrap();

    // Draw & payout round 2
    let req_draw_r2 = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::RequestDraw {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round2_pda,
        }
        .to_account_metas(None),
        data: equbchain::instruction::RequestDraw.data(),
    };
    h.send_tx(&organizer, req_draw_r2, &[&organizer]).unwrap();

    let r2 = h.get_round(&round2_pda);
    let (winner2_mem, winner2_tok) = if r2.winner_index == 0 {
        (alice_mem, alice_tok)
    } else {
        (bob_mem, bob_tok)
    };
    let payout_r2 = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Payout {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round2_pda,
            winner_member: winner2_mem,
            vault: vault_pda,
            destination: winner2_tok,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Payout.data(),
    };
    h.send_tx(&organizer, payout_r2, &[&organizer]).unwrap();

    // 11. measure claim_bond
    let claim_bond_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::ClaimBond {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_mem,
            member_token: alice_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::ClaimBond.data(),
    };
    let cu_claim = h.send_tx(&alice, claim_bond_ix, &[&alice]).unwrap();
    println!("MEASURED CU claim_bond: {} (target <= 50000)", cu_claim);
    assert!(
        cu_claim <= 50_000,
        "claim_bond exceeded budget: {}",
        cu_claim
    );
}

#[test]
fn test_pt22_error_code_coverage_matrix() {
    use equbchain::errors::EqubError;

    // Verify all 30 error codes 6000..6029 match exact order and values from SRS §9
    let all_errors = [
        (EqubError::InvalidMemberCount, 6000, "InvalidMemberCount"),
        (EqubError::InvalidContribution, 6001, "InvalidContribution"),
        (EqubError::InvalidPeriod, 6002, "InvalidPeriod"),
        (EqubError::InvalidGrace, 6003, "InvalidGrace"),
        (EqubError::InvalidBond, 6004, "InvalidBond"),
        (EqubError::MathOverflow, 6005, "MathOverflow"),
        (EqubError::NotOrganizer, 6006, "NotOrganizer"),
        (EqubError::CircleNotForming, 6007, "CircleNotForming"),
        (EqubError::CircleNotActive, 6008, "CircleNotActive"),
        (EqubError::CircleFull, 6009, "CircleFull"),
        (EqubError::NotInvited, 6010, "NotInvited"),
        (EqubError::InvalidTokenAccount, 6011, "InvalidTokenAccount"),
        (EqubError::NotReadyToActivate, 6012, "NotReadyToActivate"),
        (
            EqubError::NotExpectedThisRound,
            6013,
            "NotExpectedThisRound",
        ),
        (EqubError::AlreadyResolved, 6014, "AlreadyResolved"),
        (EqubError::RoundNotCollecting, 6015, "RoundNotCollecting"),
        (EqubError::GraceNotOver, 6016, "GraceNotOver"),
        (EqubError::RoundNotReady, 6017, "RoundNotReady"),
        (EqubError::DrawNotRequested, 6018, "DrawNotRequested"),
        (EqubError::DrawTooEarly, 6019, "DrawTooEarly"),
        (EqubError::DrawWindowExpired, 6020, "DrawWindowExpired"),
        (EqubError::DrawWindowStillOpen, 6021, "DrawWindowStillOpen"),
        (EqubError::SlotHashUnavailable, 6022, "SlotHashUnavailable"),
        (EqubError::RoundNotDrawn, 6023, "RoundNotDrawn"),
        (EqubError::NoEligibleMembers, 6024, "NoEligibleMembers"),
        (EqubError::RoundNotPaidOut, 6025, "RoundNotPaidOut"),
        (
            EqubError::TooEarlyForNextRound,
            6026,
            "TooEarlyForNextRound",
        ),
        (EqubError::NotClaimable, 6027, "NotClaimable"),
        (EqubError::WrongRound, 6028, "WrongRound"),
        (EqubError::CoverOutOfOrder, 6029, "CoverOutOfOrder"),
    ];

    assert_eq!(all_errors.len(), 30);
    for (err, expected_code, name) in all_errors {
        let code: u32 = err.into();
        assert_eq!(
            code, expected_code,
            "Error {} code mismatch: expected {}, got {}",
            name, expected_code, code
        );
    }
}
