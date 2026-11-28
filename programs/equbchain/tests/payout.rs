mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use solana_signer::Signer;

#[test]
fn test_pt09_payout_flow_and_failures() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();

    let circle_id = 501u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;

    // Create circle Rotation N=2 with bond=0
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

    // Contribute both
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

    // Request draw (winner = Alice, seat 0)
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

    // 2. Destination with wrong owner (Bob's token account for Alice's win) -> 6011
    let payout_wrong_dest = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Payout {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            winner_member: alice_mem,
            vault: vault_pda,
            destination: bob_tok,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Payout.data(),
    };
    assert_eq!(
        h.send_tx(&organizer, payout_wrong_dest, &[&organizer])
            .unwrap_err(),
        6011
    );

    // 3. Frozen destination -> fails token program CPI, round stays Drawn
    let frozen_dest = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 0);
    h.freeze_token_account(frozen_dest);
    let payout_frozen = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::Payout {
            caller: organizer.pubkey(),
            circle: circle_pda,
            round: round1_pda,
            winner_member: alice_mem,
            vault: vault_pda,
            destination: frozen_dest,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::Payout.data(),
    };
    assert!(h.send_tx(&organizer, payout_frozen, &[&organizer]).is_err());
    let r1 = h.get_round(&round1_pda);
    assert_eq!(r1.status, RoundStatus::Drawn);

    // 4. Valid payout succeeds
    let payout_valid = anchor_lang::solana_program::instruction::Instruction {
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
    let balance_before = h.token_balance(&alice_tok);
    let cu = h
        .send_tx(&organizer, payout_valid.clone(), &[&organizer])
        .unwrap();
    println!("PT-09 payout CU: {}", cu);

    let balance_after = h.token_balance(&alice_tok);
    assert_eq!(balance_after - balance_before, 2 * c);
    assert_eq!(h.token_balance(&vault_pda), 0);

    let r1 = h.get_round(&round1_pda);
    assert_eq!(r1.status, RoundStatus::PaidOut);
    assert_eq!(r1.pot, 2 * c);
    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.pot_held, 0);
    let alice_state = h.get_member(&alice_mem);
    assert_eq!(alice_state.won_round, 1);

    // 5. Second payout call -> 6023 (RoundAlreadyPaidOut)
    assert_eq!(
        h.send_tx(&organizer, payout_valid, &[&organizer])
            .unwrap_err(),
        6023
    );
}
