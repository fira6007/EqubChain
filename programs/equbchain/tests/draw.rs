mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::draw::select_winner;
use equbchain::state::*;
use sha2::{Digest, Sha256};
use solana_signer::Signer;

#[test]
fn test_pt07_lottery_draw_flow() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 401u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

    // Create circle Lottery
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

    // 1. Try request_draw when not ready -> 6017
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
    assert_eq!(
        h.send_tx(&organizer, req_draw_ix.clone(), &[&organizer])
            .unwrap_err(),
        6017
    );

    // 2. Try settle_draw without request -> 6018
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
    assert_eq!(
        h.send_tx(&organizer, settle_draw_ix.clone(), &[&organizer])
            .unwrap_err(),
        6018
    );

    // All contribute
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

    // Now request_draw succeeds
    h.warp(100, 1_000_000);
    let cu = h.send_tx(&organizer, req_draw_ix, &[&organizer]).unwrap();
    println!("PT-07 request_draw CU: {}", cu);

    let round1 = h.get_round(&round1_pda);
    assert_eq!(round1.status, RoundStatus::DrawRequested);
    assert_eq!(round1.commit_slot, 100 + COMMIT_DELAY_SLOTS);
    assert_eq!(round1.eligible_mask, 0b111);

    // 3. Settle at slot <= commit_slot -> 6019
    h.warp(103, 1_000_010);
    assert_eq!(
        h.send_tx(&organizer, settle_draw_ix.clone(), &[&organizer])
            .unwrap_err(),
        6019
    );

    // Populate SlotHashes with entropy at commit_slot (103)
    let commit_slot = 103u64;
    let mut hasher = Sha256::new();
    hasher.update(commit_slot.to_le_bytes());
    let dummy_hash: [u8; 32] = hasher.finalize().into();
    h.set_slot_hashes(&[(commit_slot, dummy_hash)]);

    // Warp past commit slot (104)
    h.warp(104, 1_000_020);

    // 4. Settle succeeds
    let cu_settle = h
        .send_tx(&organizer, settle_draw_ix, &[&organizer])
        .unwrap();
    println!("PT-07 settle_draw CU: {}", cu_settle);

    let round1 = h.get_round(&round1_pda);
    assert_eq!(round1.status, RoundStatus::Drawn);
    assert_eq!(round1.entropy_slot, commit_slot);
    assert_eq!(round1.entropy, dummy_hash);
    assert_eq!(round1.draw_method, DrawMethod::Lottery);

    // Calculate expected winner using pure draw::derive_randomness and draw::select_winner
    let rnd = equbchain::draw::derive_randomness(&dummy_hash, &circle_pda, 1, 0b111);
    let (expected_winner, _, _) = select_winner(0b111, &rnd).unwrap();
    assert_eq!(round1.winner_index, expected_winner);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.won_mask, 1u64 << expected_winner);
}

#[test]
fn test_pt08_draw_expiry_and_fallback() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 402u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

    // Create circle Lottery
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

    // Request draw at slot 100 -> commit_slot = 103
    h.warp(100, 1_000_000);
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
    h.send_tx(&organizer, req_draw_ix.clone(), &[&organizer])
        .unwrap();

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

    // 1. Re-request before window expired -> 6021
    h.warp(110, 1_000_010);
    assert_eq!(
        h.send_tx(&organizer, req_draw_ix.clone(), &[&organizer])
            .unwrap_err(),
        6021
    );

    // 2. Settle after window expired (103 + 150 = 253; slot = 254) -> 6020
    h.warp(254, 1_000_200);
    assert_eq!(
        h.send_tx(&organizer, settle_draw_ix.clone(), &[&organizer])
            .unwrap_err(),
        6020
    );

    // 3. Re-request after window expired succeeds (attempt 2)
    h.send_tx(&organizer, req_draw_ix.clone(), &[&organizer])
        .unwrap();
    let r1 = h.get_round(&round1_pda);
    assert_eq!(r1.draw_attempts, 2);
    assert_eq!(r1.commit_slot, 254 + COMMIT_DELAY_SLOTS);

    // 4. Test missing SlotHashes entry >= commit -> 6022
    h.warp(260, 1_000_210);
    // Set slot hashes with only older slot (200 < commit 257)
    h.set_slot_hashes(&[(200, [0x11; 32])]);
    assert_eq!(
        h.send_tx(&organizer, settle_draw_ix.clone(), &[&organizer])
            .unwrap_err(),
        6022
    );

    // 5. Test skipped commit slot uses next slot >= commit_slot
    // commit is 257, but slot hashes has 258 and 259
    h.set_slot_hashes(&[(259, [0x33; 32]), (258, [0x22; 32])]);
    h.warp(260, 1_000_220);
    h.send_tx(&organizer, settle_draw_ix, &[&organizer])
        .unwrap();

    let r1 = h.get_round(&round1_pda);
    assert_eq!(r1.status, RoundStatus::Drawn);
    assert_eq!(r1.entropy_slot, 258);
    assert_eq!(r1.entropy, [0x22; 32]);
}

#[test]
fn test_pt10_rotation_and_sole() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();

    let circle_id = 403u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;

    // Create circle Rotation N=2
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
            bond: 0,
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

    // Round 1 contribute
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

    // Request draw for Round 1: in Rotation, seat 0 (Alice) wins with DrawMethod::Rotation
    let req_draw_r1 = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::RequestDraw {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
        }
        .to_account_metas(None),
        data: equbchain::instruction::RequestDraw.data(),
    };
    h.send_tx(&organizer, req_draw_r1, &[&organizer]).unwrap();

    let r1 = h.get_round(&round1_pda);
    assert_eq!(r1.status, RoundStatus::Drawn);
    assert_eq!(r1.winner_index, 0); // Alice
    assert_eq!(r1.draw_method, DrawMethod::Rotation);

    // Payout Round 1
    let payout_r1 = anchor_lang::solana_program::instruction::Instruction {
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
    h.send_tx(&organizer, payout_r1, &[&organizer]).unwrap();

    // Open Round 2
    h.warp(100, r1.deadline + 1);
    let open_r2 = anchor_lang::solana_program::instruction::Instruction {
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
    h.send_tx(&organizer, open_r2, &[&organizer]).unwrap();

    // Round 2 contribute
    for (kp, mem, tok) in [(&alice, alice_mem, alice_tok), (&bob, bob_mem, bob_tok)] {
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::Contribute {
                wallet: kp.pubkey(),
                circle: circle_pda,
                round: round2_pda,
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

    // Request draw for Round 2: exactly 1 eligible remaining (Bob, seat 1) -> DrawMethod::Sole!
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
    assert_eq!(r2.status, RoundStatus::Drawn);
    assert_eq!(r2.winner_index, 1); // Bob
    assert_eq!(r2.draw_method, DrawMethod::Sole);
}
