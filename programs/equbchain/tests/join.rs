mod common;

use anchor_lang::{prelude::*, solana_program::system_program, InstructionData, ToAccountMetas};
use anchor_spl::token::spl_token;
use common::TestHarness;
use equbchain::constants::*;
use equbchain::state::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

#[test]
fn test_pt03_join_circle_success() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();

    let circle_id = 201u64;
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

    // Alice joins (seat 0)
    let alice_token = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);
    let (alice_member_pda, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let join_alice_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_member_pda,
            member_token: alice_token,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    let cu1 = h.send_tx(&alice, join_alice_ix, &[&alice]).unwrap();
    println!("PT-03 Alice join CU: {}", cu1);

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.joined_mask, 0b001);
    assert_eq!(circle.bonds_held, bond);
    let alice_mem = h.get_member(&alice_member_pda);
    assert_eq!(alice_mem.index, 0);
    assert_eq!(alice_mem.bond_remaining, bond);
    assert_eq!(alice_mem.status, MemberStatus::Active);
    assert_eq!(h.token_balance(&vault_pda), bond);
    assert_eq!(h.token_balance(&alice_token), 40_000_000);

    // Bob joins (seat 1)
    let bob_token = h.create_token_account(bob.pubkey(), h.mint.pubkey(), 50_000_000);
    let (bob_member_pda, _) = h.member_pda(&circle_pda, &bob.pubkey());
    let join_bob_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: bob.pubkey(),
            circle: circle_pda,
            member: bob_member_pda,
            member_token: bob_token,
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

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.joined_mask, 0b011);
    assert_eq!(circle.bonds_held, 2 * bond);
    let bob_mem = h.get_member(&bob_member_pda);
    assert_eq!(bob_mem.index, 1);

    // Carol joins (seat 2)
    let carol_token = h.create_token_account(carol.pubkey(), h.mint.pubkey(), 50_000_000);
    let (carol_member_pda, _) = h.member_pda(&circle_pda, &carol.pubkey());
    let join_carol_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: carol.pubkey(),
            circle: circle_pda,
            member: carol_member_pda,
            member_token: carol_token,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    h.send_tx(&carol, join_carol_ix, &[&carol]).unwrap();

    let circle = h.get_circle(&circle_pda);
    assert_eq!(circle.joined_mask, 0b111);
    assert_eq!(circle.bonds_held, 3 * bond);
    let carol_mem = h.get_member(&carol_member_pda);
    assert_eq!(carol_mem.index, 2);
    assert_eq!(h.token_balance(&vault_pda), 3 * bond);
}

#[test]
fn test_pt04_join_circle_failures() {
    let mut h = TestHarness::new();
    let organizer = h.organizer();
    let alice = h.alice();
    let bob = h.bob();
    let carol = h.carol();
    let stranger = h.stranger();

    let circle_id = 202u64;
    let (circle_pda, _) = h.circle_pda(&organizer.pubkey(), circle_id);
    let (vault_pda, _) = h.vault_pda(&circle_pda);

    let period = if cfg!(feature = "demo") {
        60
    } else {
        WEEK_SECS
    };
    let c = 10_000_000u64;
    let bond = 10_000_000u64;

    // Create circle N=3 with InviteOnly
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
            join_mode: JoinMode::InviteOnly,
            metadata_hash: [0u8; 32],
        }
        .data(),
    };
    h.send_tx(&organizer, create_ix, &[&organizer]).unwrap();

    // 1. Non-organizer tries to create invite -> 6006
    println!("CHECKPOINT 1");
    let (alice_invite_pda, _) = h.invite_pda(&circle_pda, &alice.pubkey());
    let create_invite_bad_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CreateInvite {
            organizer: stranger.pubkey(),
            circle: circle_pda,
            invite: alice_invite_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CreateInvite {
            invitee: alice.pubkey(),
        }
        .data(),
    };
    assert_eq!(
        h.send_tx(&stranger, create_invite_bad_ix, &[&stranger])
            .unwrap_err(),
        6006
    );

    // 2. Alice tries to join InviteOnly circle without invite -> 6010
    println!("CHECKPOINT 2");
    let alice_token = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);
    let (alice_member_pda, _) = h.member_pda(&circle_pda, &alice.pubkey());
    let join_alice_no_invite = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_member_pda,
            member_token: alice_token,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    assert_eq!(
        h.send_tx(&alice, join_alice_no_invite, &[&alice])
            .unwrap_err(),
        6010
    );

    // 3. Organizer creates invite for Alice -> success
    println!("CHECKPOINT 3");
    let create_invite_good = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CreateInvite {
            organizer: organizer.pubkey(),
            circle: circle_pda,
            invite: alice_invite_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CreateInvite {
            invitee: alice.pubkey(),
        }
        .data(),
    };
    h.send_tx(&organizer, create_invite_good, &[&organizer])
        .unwrap();

    // 4. Frozen ATA -> 6011
    println!("CHECKPOINT 4");
    let frozen_token = h.create_token_account(alice.pubkey(), h.mint.pubkey(), 50_000_000);
    h.freeze_token_account(frozen_token);
    let join_alice_frozen = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_member_pda,
            member_token: frozen_token,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: Some(alice_invite_pda),
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    assert_eq!(
        h.send_tx(&alice, join_alice_frozen, &[&alice]).unwrap_err(),
        6011
    );

    // 5. Wrong mint ATA -> 6011
    println!("CHECKPOINT 5");
    let other_mint = Keypair::new();
    h.init_mint(other_mint.pubkey(), organizer.pubkey(), 6);
    let wrong_mint_token = h.create_token_account(alice.pubkey(), other_mint.pubkey(), 50_000_000);
    let join_alice_wrong_mint = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_member_pda,
            member_token: wrong_mint_token,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: Some(alice_invite_pda),
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    assert_eq!(
        h.send_tx(&alice, join_alice_wrong_mint, &[&alice])
            .unwrap_err(),
        6011
    );

    // 6. Alice joins with valid invite -> succeeds and invite is closed
    let join_alice_valid = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_member_pda,
            member_token: alice_token,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: Some(alice_invite_pda),
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    h.send_tx(&alice, join_alice_valid, &[&alice]).unwrap();
    // Invite account closed (data length 0 or lamports 0)
    assert!(h
        .svm
        .get_account(&alice_invite_pda)
        .map(|a| a.lamports == 0 || a.data.is_empty())
        .unwrap_or(true));

    // 7. Duplicate join by Alice -> fails (account already initialized)
    let join_alice_dup = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: alice.pubkey(),
            circle: circle_pda,
            member: alice_member_pda,
            member_token: alice_token,
            vault: vault_pda,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    assert!(h.send_tx(&alice, join_alice_dup, &[&alice]).is_err());

    // Switch join_mode to Open by testing in a new open circle for 4th member & join after activation
    let circle_id_open = 203u64;
    let (circle_open, _) = h.circle_pda(&organizer.pubkey(), circle_id_open);
    let (vault_open, _) = h.vault_pda(&circle_open);
    let create_open_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::CreateCircle {
            organizer: organizer.pubkey(),
            circle: circle_open,
            vault: vault_open,
            mint: h.mint.pubkey(),
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::CreateCircle {
            circle_id: circle_id_open,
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
    h.send_tx(&organizer, create_open_ix, &[&organizer])
        .unwrap();

    // Alice, Bob, Carol join open circle
    for (wallet, kp) in [(&alice, &alice), (&bob, &bob), (&carol, &carol)] {
        let (mem_pda, _) = h.member_pda(&circle_open, &wallet.pubkey());
        let tok = h.create_token_account(wallet.pubkey(), h.mint.pubkey(), 50_000_000);
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: h.program_id,
            accounts: equbchain::accounts::JoinCircle {
                wallet: wallet.pubkey(),
                circle: circle_open,
                member: mem_pda,
                member_token: tok,
                vault: vault_open,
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

    // 8. 4th wallet joins full circle -> 6009
    let (stranger_mem, _) = h.member_pda(&circle_open, &stranger.pubkey());
    let stranger_tok = h.create_token_account(stranger.pubkey(), h.mint.pubkey(), 50_000_000);
    let join_4th = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: stranger.pubkey(),
            circle: circle_open,
            member: stranger_mem,
            member_token: stranger_tok,
            vault: vault_open,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    assert_eq!(
        h.send_tx(&stranger, join_4th, &[&stranger]).unwrap_err(),
        6009
    );

    // 9. Activate circle, then join -> 6007
    let (round1_pda, _) = h.round_pda(&circle_open, 1);
    let activate_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::ActivateCircle {
            payer: organizer.pubkey(),
            circle: circle_open,
            round: round1_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::ActivateCircle.data(),
    };
    h.send_tx(&organizer, activate_ix, &[&organizer]).unwrap();

    let join_after_activate = anchor_lang::solana_program::instruction::Instruction {
        program_id: h.program_id,
        accounts: equbchain::accounts::JoinCircle {
            wallet: stranger.pubkey(),
            circle: circle_open,
            member: stranger_mem,
            member_token: stranger_tok,
            vault: vault_open,
            mint: h.mint.pubkey(),
            invite: None,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: equbchain::instruction::JoinCircle.data(),
    };
    assert_eq!(
        h.send_tx(&stranger, join_after_activate, &[&stranger])
            .unwrap_err(),
        6007
    );
}
