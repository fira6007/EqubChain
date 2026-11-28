mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use solana_signer::Signer;

#[test]
fn test_pt17_leave_and_cancel_circle() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let stranger = h.stranger();

    let circle_id = 701u64;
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

    let (alice_mem, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let alice_tok = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);

    // Alice joins (seat 0)
    let join_alice = anchor_lang::solana_program::instruction::Instruction {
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
    h.send_tx(&alice, join_alice, &[&alice]).unwrap();
    assert_eq!(h.get_circle(&circle_pda).joined_mask, 0b001);
    assert_eq!(h.token_balance(&vault_pda), bond);

    // Alice leaves circle while Forming -> bond refunded, seat bit cleared, account closed
    let leave_alice = anchor_lang::solana_program::instruction::Instruction {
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
    let cu = h.send_tx(&alice, leave_alice, &[&alice]).unwrap();
    println!("PT-17 leave_circle CU: {}", cu);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.joined_mask, 0);
    assert_eq!(circle.bonds_held, 0);
    assert_eq!(h.token_balance(&vault_pda), 0);
    assert_eq!(h.token_balance(&alice_tok), 50_000_000); // Refunded

    // Bob joins -> reuses seat 0!
    let (bob_mem, _) = h.member_pda(&circle_pda, &bob.pubkey());
    let bob_tok = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);
    let join_bob = anchor_lang::solana_program::instruction::Instruction {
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
    h.send_tx(&bob, join_bob, &[&bob]).unwrap();
    let bob_state = h.get_member(&bob_mem);
    assert_eq!(bob_state.index, 0); // Seat 0 reused!

    // 1. Stranger tries to cancel circle -> 6006 (NotOrganizer)
    let cancel_stranger = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CancelCircle {
            organizer: stranger.pubkey(),
            circle: circle_pda,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CancelCircle.data(),
    };
    assert_eq!(
        h.send_tx(&stranger, cancel_stranger, &[&stranger])
            .unwrap_err(),
        6006
    );

    // 2. Organizer cancels circle -> status Cancelled
    let cancel_organizer = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CancelCircle {
            organizer: organizer.pubkey(),
            circle: circle_pda,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CancelCircle.data(),
    };
    let cu_cancel = h
        .send_tx(&organizer, cancel_organizer, &[&organizer])
        .unwrap();
    println!("PT-17 cancel_circle CU: {}", cu_cancel);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.status, CircleStatus::Cancelled);

    // 3. Bob claims bond after circle Cancelled -> bond refunded and member account closed
    let claim_bob = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::ClaimBond {
            wallet: bob.pubkey(),
            circle: circle_pda,
            member: bob_mem,
            member_token: bob_tok,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::ClaimBond.data(),
    };
    let cu_claim = h.send_tx(&bob, claim_bob, &[&bob]).unwrap();
    println!("PT-17 claim_bond CU: {}", cu_claim);

    assert_eq!(h.token_balance(&vault_pda), 0);
    assert_eq!(h.token_balance(&bob_tok), 50_000_000);
}

#[test]
fn test_pt15_pt16_permissionless_and_security_negatives() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let stranger = h.stranger();

    let circle_id = 702u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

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
    let (round2_pda, _) = h.round_pda(&circle_pda, 2);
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

    // PT-15: Stranger permissionlessly activates circle
    let activate_by_stranger = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::ActivateCircle {
            payer: stranger.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::ActivateCircle.data(),
    };
    h.send_tx(&stranger, activate_by_stranger, &[&stranger])
        .unwrap();

    // PT-16: Claim bond while circle is Active -> 6027 (CircleStillActive)
    let claim_while_active = anchor_lang::solana_program::instruction::Instruction {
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
    assert_eq!(
        h.send_tx(&alice, claim_while_active, &[&alice])
            .unwrap_err(),
        6027
    );

    // PT-16: Leave circle while circle is Active -> 6007 (CircleNotForming)
    let leave_while_active = anchor_lang::solana_program::instruction::Instruction {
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
    assert_eq!(
        h.send_tx(&alice, leave_while_active, &[&alice])
            .unwrap_err(),
        6007
    );

    // PT-16: Cancel circle while Active -> 6007 (CircleNotForming)
    let cancel_while_active = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CancelCircle {
            organizer: organizer.pubkey(),
            circle: circle_pda,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CancelCircle.data(),
    };
    assert_eq!(
        h.send_tx(&organizer, cancel_while_active, &[&organizer])
            .unwrap_err(),
        6007
    );

    // Both contribute
    for (kp, mem, tok) in [(&alice, alice_mem, alice_tok), (&bob, bob_mem, bob_tok)] {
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

    // PT-15: Stranger permissionlessly requests draw
    let req_draw_stranger = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::RequestDraw {
            caller: stranger.pubkey(),
            circle: circle_pda,
            round: round1_pda,
        }
        .to_account_metas(None),
        data: equbchain::instruction::RequestDraw.data(),
    };
    h.send_tx(&stranger, req_draw_stranger, &[&stranger])
        .unwrap();

    // PT-15: Stranger permissionlessly executes payout
    let payout_stranger = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Payout {
            caller: stranger.pubkey(),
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
    h.send_tx(&stranger, payout_stranger, &[&stranger]).unwrap();

    // PT-15: Stranger permissionlessly opens next round
    let r1 = h.get_round(&round1_pda);
    h.warp(100, r1.deadline + 1);
    let open_next_stranger = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::OpenNextRound {
            payer: stranger.pubkey(),
            circle: circle_pda,
            prev_round: round1_pda,
            next_round: round2_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::OpenNextRound.data(),
    };
    h.send_tx(&stranger, open_next_stranger, &[&stranger])
        .unwrap();
}
