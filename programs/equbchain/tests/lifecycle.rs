mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use sha2::{Digest, Sha256};
use solana_signer::Signer;

#[test]
fn test_pt11_lottery_lifecycle_invariants() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 801u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

    let (alice_mem, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let (bob_mem, _) = h.member_pda(&circle_pda, &bob.pubkey());
    let (carol_mem, _) = h.member_pda(&circle_pda, &carol.pubkey());
    let members = [alice_mem, bob_mem, carol_mem];

    let alice_tok = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);
    let bob_tok = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);
    let carol_tok = h.create_token_account(carol.pubkey(), h.mint.pubkey(), 50_000_000);

    // Initial total tokens = 150_000_000
    let total_tokens_start =
        h.token_balance(&alice_tok) + h.token_balance(&bob_tok) + h.token_balance(&carol_tok);

    // 1. Create circle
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
    h.assert_invariants(&circle_pda, &[], &[], 0);

    // 2. Members join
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
    h.assert_invariants(&circle_pda, &[], &members, 0);

    let (round1_pda, _) = h.round_pda(&circle_pda, 1);
    let (round2_pda, _) = h.round_pda(&circle_pda, 2);
    let (round3_pda, _) = h.round_pda(&circle_pda, 3);
    let mut rounds = vec![];

    // 3. Activate circle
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
    rounds.push(round1_pda);
    h.assert_invariants(&circle_pda, &rounds, &members, 0);

    let members_kps = [
        (&alice, alice_mem, alice_tok),
        (&bob, bob_mem, bob_tok),
        (&carol, carol_mem, carol_tok),
    ];

    // Play out 3 rounds
    for round_num in 1..=3u8 {
        let cur_round_pda = if round_num == 1 {
            round1_pda
        } else if round_num == 2 {
            round2_pda
        } else {
            round3_pda
        };

        // All 3 contribute
        for (kp, mem, tok) in &members_kps {
            let ix = anchor_lang::solana_program::instruction::Instruction {
                program_id: h.program_id,
                accounts: equbchain::accounts::Contribute {
                    wallet: kp.pubkey(),
                    circle: circle_pda,
                    round: cur_round_pda,
                    member: *mem,
                    member_token: *tok,
                    vault: vault_pda,
                    mint: h.mint.pubkey(),
                    token_program: spl_token::ID,
                }
                .to_account_metas(None),
                data: equbchain::instruction::Contribute.data(),
            };
            h.send_tx(kp, ix, &[kp]).unwrap();
            h.assert_invariants(&circle_pda, &rounds, &members, 0);
        }

        // Request draw
        let current_slot = 100u64 * (round_num as u64);
        h.warp(current_slot, 1_000_000 + (round_num as i64) * 100);
        let req_draw_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::RequestDraw {
                caller: organizer.pubkey(),
                circle: circle_pda,
                round: cur_round_pda,
            }
            .to_account_metas(None),
            data: equbchain::instruction::RequestDraw.data(),
        };
        h.send_tx(&organizer, req_draw_ix, &[&organizer]).unwrap();
        h.assert_invariants(&circle_pda, &rounds, &members, 0);

        // If Lottery (round 1 and 2), settle with SlotHashes; if round 3 and exactly 1 remains, it is Sole!
        let round_state = h.get_round(&cur_round_pda);
        if round_state.status == RoundStatus::DrawRequested {
            let commit_slot = round_state.commit_slot;
            let mut hasher = Sha256::new();
            hasher.update(commit_slot.to_le_bytes());
            let dummy_hash: [u8; 32] = hasher.finalize().into();
            h.set_slot_hashes(&[(commit_slot, dummy_hash)]);
            h.warp(commit_slot + 1, 1_000_000 + (round_num as i64) * 100 + 10);

            let settle_ix = anchor_lang::solana_program::instruction::Instruction {
                program_id: h.program_id,
                accounts: equbchain::accounts::SettleDraw {
                    caller: organizer.pubkey(),
                    circle: circle_pda,
                    round: cur_round_pda,
                    slot_hashes: equbchain::instructions::settle_draw::SYSVAR_SLOT_HASHES,
                }
                .to_account_metas(None),
                data: equbchain::instruction::SettleDraw.data(),
            };
            h.send_tx(&organizer, settle_ix, &[&organizer]).unwrap();
            h.assert_invariants(&circle_pda, &rounds, &members, 0);
        }

        // Payout to round winner
        let round_state = h.get_round(&cur_round_pda);
        assert_eq!(round_state.status, RoundStatus::Drawn);
        let winner_seat = round_state.winner_index;
        let (_winner_kp, winner_mem, winner_tok) = &members_kps[winner_seat as usize];

        let payout_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::Payout {
                caller: organizer.pubkey(),
                circle: circle_pda,
                round: cur_round_pda,
                winner_member: *winner_mem,
                vault: vault_pda,
                destination: *winner_tok,
                mint: h.mint.pubkey(),
                token_program: spl_token::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::Payout.data(),
        };
        h.send_tx(&organizer, payout_ix, &[&organizer]).unwrap();
        h.assert_invariants(&circle_pda, &rounds, &members, 0);

        // Open next round if round < 3
        if round_num < 3 {
            let next_round_pda = if round_num == 1 {
                round2_pda
            } else {
                round3_pda
            };
            let r_cur = h.get_round(&cur_round_pda);
            h.warp(current_slot + 20, r_cur.deadline + 1);

            let open_next_ix = anchor_lang::solana_program::instruction::Instruction {
                program_id: h.program_id,
                accounts: equbchain::accounts::OpenNextRound {
                    payer: organizer.pubkey(),
                    circle: circle_pda,
                    prev_round: cur_round_pda,
                    next_round: next_round_pda,
                    system_program: system_program::ID,
                }
                .to_account_metas(None),
                data: equbchain::instruction::OpenNextRound.data(),
            };
            h.send_tx(&organizer, open_next_ix, &[&organizer]).unwrap();
            rounds.push(next_round_pda);
            h.assert_invariants(&circle_pda, &rounds, &members, 0);
        }
    }

    // After round 3 payout: Circle is Completed!
    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.status, CircleStatus::Completed);
    assert_eq!(circle.won_mask, 0b111);

    // All members claim their bond back
    for (kp, mem, tok) in &members_kps {
        let claim_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::ClaimBond {
                wallet: kp.pubkey(),
                circle: circle_pda,
                member: *mem,
                member_token: *tok,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                token_program: spl_token::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::ClaimBond.data(),
        };
        h.send_tx(kp, claim_ix, &[kp]).unwrap();
    }

    // Vault is 0
    assert_eq!(h.token_balance(&vault_pda), 0);

    // Token conservation: Total tokens held by alice, bob, carol = initial 150_000_000
    let total_tokens_end =
        h.token_balance(&alice_tok) + h.token_balance(&bob_tok) + h.token_balance(&carol_tok);
    assert_eq!(total_tokens_end, total_tokens_start);
}

#[test]
fn test_pt12_rotation_lifecycle_zero_bond() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 802u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 0u64;

    let (alice_mem, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let (bob_mem, _) = h.member_pda(&circle_pda, &bob.pubkey());
    let (carol_mem, _) = h.member_pda(&circle_pda, &carol.pubkey());
    let _members = [alice_mem, bob_mem, carol_mem];

    let alice_tok = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);
    let bob_tok = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);
    let carol_tok = h.create_token_account(carol.pubkey(), h.mint.pubkey(), 50_000_000);

    // 1. Create circle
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

    // 2. Members join with bond = 0 (no transfer)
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
    assert_eq!(h.token_balance(&vault_pda), 0);

    let (round1_pda, _) = h.round_pda(&circle_pda, 1);
    let (round2_pda, _) = h.round_pda(&circle_pda, 2);
    let (round3_pda, _) = h.round_pda(&circle_pda, 3);
    let mut rounds = vec![];

    // 3. Activate circle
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
    rounds.push(round1_pda);

    let members_kps = [
        (&alice, alice_mem, alice_tok),
        (&bob, bob_mem, bob_tok),
        (&carol, carol_mem, carol_tok),
    ];

    for round_num in 1..=3u8 {
        let cur_round_pda = if round_num == 1 {
            round1_pda
        } else if round_num == 2 {
            round2_pda
        } else {
            round3_pda
        };

        // All 3 contribute
        for (kp, mem, tok) in &members_kps {
            let ix = anchor_lang::solana_program::instruction::Instruction {
                program_id: h.program_id,
                accounts: equbchain::accounts::Contribute {
                    wallet: kp.pubkey(),
                    circle: circle_pda,
                    round: cur_round_pda,
                    member: *mem,
                    member_token: *tok,
                    vault: vault_pda,
                    mint: h.mint.pubkey(),
                    token_program: spl_token::ID,
                }
                .to_account_metas(None),
                data: equbchain::instruction::Contribute.data(),
            };
            h.send_tx(kp, ix, &[kp]).unwrap();
        }

        // Request draw (Rotation immediately draws seats in order: 0, 1, 2)
        let req_draw_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::RequestDraw {
                caller: organizer.pubkey(),
                circle: circle_pda,
                round: cur_round_pda,
            }
            .to_account_metas(None),
            data: equbchain::instruction::RequestDraw.data(),
        };
        h.send_tx(&organizer, req_draw_ix, &[&organizer]).unwrap();

        let round_state = h.get_round(&cur_round_pda);
        assert_eq!(round_state.status, RoundStatus::Drawn);
        let expected_seat = round_num - 1;
        assert_eq!(round_state.winner_index, expected_seat);

        // Payout
        let (_winner_kp, winner_mem, winner_tok) = &members_kps[expected_seat as usize];
        let payout_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::Payout {
                caller: organizer.pubkey(),
                circle: circle_pda,
                round: cur_round_pda,
                winner_member: *winner_mem,
                vault: vault_pda,
                destination: *winner_tok,
                mint: h.mint.pubkey(),
                token_program: spl_token::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::Payout.data(),
        };
        h.send_tx(&organizer, payout_ix, &[&organizer]).unwrap();

        // Open next round
        if round_num < 3 {
            let next_round_pda = if round_num == 1 {
                round2_pda
            } else {
                round3_pda
            };
            let r_cur = h.get_round(&cur_round_pda);
            h.warp(100 * round_num as u64, r_cur.deadline + 1);

            let open_next_ix = anchor_lang::solana_program::instruction::Instruction {
                program_id: h.program_id,
                accounts: equbchain::accounts::OpenNextRound {
                    payer: organizer.pubkey(),
                    circle: circle_pda,
                    prev_round: cur_round_pda,
                    next_round: next_round_pda,
                    system_program: system_program::ID,
                }
                .to_account_metas(None),
                data: equbchain::instruction::OpenNextRound.data(),
            };
            h.send_tx(&organizer, open_next_ix, &[&organizer]).unwrap();
            rounds.push(next_round_pda);
        }
    }

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.status, CircleStatus::Completed);

    // Claim bond with 0 closes the account without transferring tokens
    for (kp, mem, tok) in &members_kps {
        let claim_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::ClaimBond {
                wallet: kp.pubkey(),
                circle: circle_pda,
                member: *mem,
                member_token: *tok,
                vault: vault_pda,
                mint: h.mint.pubkey(),
                token_program: spl_token::ID,
            }
            .to_account_metas(None),
            data: equbchain::instruction::ClaimBond.data(),
        };
        h.send_tx(kp, claim_ix, &[kp]).unwrap();
    }

    assert_eq!(h.token_balance(&vault_pda), 0);
}
