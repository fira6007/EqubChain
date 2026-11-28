#![allow(dead_code)]

use anchor_lang::{
    prelude::*, solana_program::instruction::Instruction, solana_program::program_pack::Pack,
    AccountDeserialize,
};
use anchor_spl::token::spl_token;
use anchor_spl::token::spl_token::state::{
    Account as TokenAccountState, AccountState, Mint as MintState,
};
use litesvm::LiteSVM;
use solana_account::Account;
use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;
use std::path::PathBuf;

use equbchain::constants::*;
use equbchain::masks::full_mask;
use equbchain::state::*;

pub const SYSVAR_SLOT_HASHES_PUBKEY: Pubkey =
    pubkey!("SysvarS1otHashes111111111111111111111111111");
pub const SYSVAR_OWNER_PUBKEY: Pubkey = pubkey!("Sysvar1111111111111111111111111111111111111");

pub struct TestHarness {
    pub svm: LiteSVM,
    pub program_id: Pubkey,
    pub organizer: Keypair,
    pub alice: Keypair,
    pub bob: Keypair,
    pub carol: Keypair,
    pub stranger: Keypair,
    pub mint: Keypair,
}

impl TestHarness {
    pub fn new() -> Self {
        let mut svm = LiteSVM::new();
        let program_id = equbchain::id();

        let so_path = match std::env::var("EQUB_SO") {
            Ok(val) => PathBuf::from(val),
            Err(_) => {
                let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
                if cfg!(feature = "demo") {
                    manifest_dir.join("../../target/deploy/equbchain-demo.so")
                } else {
                    manifest_dir.join("../../target/deploy/equbchain.so")
                }
            }
        };

        let bytes = std::fs::read(&so_path)
            .unwrap_or_else(|_| panic!("Failed to read equbchain.so from {:?}", so_path));
        svm.add_program(program_id, &bytes).unwrap();

        let organizer = Keypair::new();
        let alice = Keypair::new();
        let bob = Keypair::new();
        let carol = Keypair::new();
        let stranger = Keypair::new();
        let mint = Keypair::new();

        for kp in [&organizer, &alice, &bob, &carol, &stranger] {
            svm.airdrop(&kp.pubkey(), 10_000_000_000).unwrap();
        }

        let mut harness = Self {
            svm,
            program_id,
            organizer,
            alice,
            bob,
            carol,
            stranger,
            mint,
        };

        harness.init_mint(harness.mint.pubkey(), harness.organizer.pubkey(), 6);
        harness
    }

    pub fn organizer(&self) -> Keypair {
        self.organizer.insecure_clone()
    }

    pub fn alice(&self) -> Keypair {
        self.alice.insecure_clone()
    }

    pub fn bob(&self) -> Keypair {
        self.bob.insecure_clone()
    }

    pub fn carol(&self) -> Keypair {
        self.carol.insecure_clone()
    }

    pub fn stranger(&self) -> Keypair {
        self.stranger.insecure_clone()
    }

    pub fn init_mint(&mut self, mint_pubkey: Pubkey, authority: Pubkey, decimals: u8) {
        let mut data = vec![0u8; MintState::LEN];
        let mint_state = MintState {
            mint_authority: anchor_lang::solana_program::program_option::COption::Some(authority),
            supply: 0,
            decimals,
            is_initialized: true,
            freeze_authority: anchor_lang::solana_program::program_option::COption::Some(authority),
        };
        MintState::pack(mint_state, &mut data).unwrap();

        let rent = 2_039_280;
        let account = Account {
            lamports: rent,
            data,
            owner: spl_token::ID,
            executable: false,
            rent_epoch: 0,
        };
        self.svm.set_account(mint_pubkey, account).unwrap();
    }

    pub fn create_token_account(
        &mut self,
        owner: Pubkey,
        mint: Pubkey,
        initial_amount: u64,
    ) -> Pubkey {
        let kp = Keypair::new();
        let address = kp.pubkey();
        self.create_token_account_at(address, owner, mint, initial_amount);
        address
    }

    pub fn create_token_account_at(
        &mut self,
        address: Pubkey,
        owner: Pubkey,
        mint: Pubkey,
        initial_amount: u64,
    ) {
        let mut data = vec![0u8; TokenAccountState::LEN];
        let account_state = TokenAccountState {
            mint,
            owner,
            amount: initial_amount,
            delegate: anchor_lang::solana_program::program_option::COption::None,
            state: AccountState::Initialized,
            is_native: anchor_lang::solana_program::program_option::COption::None,
            delegated_amount: 0,
            close_authority: anchor_lang::solana_program::program_option::COption::None,
        };
        TokenAccountState::pack(account_state, &mut data).unwrap();

        let rent = 2_039_280;
        let account = Account {
            lamports: rent,
            data,
            owner: spl_token::ID,
            executable: false,
            rent_epoch: 0,
        };
        self.svm.set_account(address, account).unwrap();
    }

    pub fn freeze_token_account(&mut self, address: Pubkey) {
        let mut account = self.svm.get_account(&address).unwrap();
        let mut state = TokenAccountState::unpack(&account.data).unwrap();
        state.state = AccountState::Frozen;
        TokenAccountState::pack(state, &mut account.data).unwrap();
        self.svm.set_account(address, account).unwrap();
    }

    pub fn token_balance(&self, address: &Pubkey) -> u64 {
        match self.svm.get_account(address) {
            Some(account) => TokenAccountState::unpack(&account.data)
                .map(|s| s.amount)
                .unwrap_or(0),
            None => 0,
        }
    }

    pub fn warp(&mut self, slot: u64, unix_ts: i64) {
        let mut clock = self.svm.get_sysvar::<Clock>();
        clock.slot = slot;
        clock.unix_timestamp = unix_ts;
        self.svm.set_sysvar(&clock);
    }

    pub fn set_slot_hashes(&mut self, entries: &[(u64, [u8; 32])]) {
        let mut data = Vec::with_capacity(8 + entries.len() * 40);
        data.extend_from_slice(&(entries.len() as u64).to_le_bytes());
        for (slot, hash) in entries {
            data.extend_from_slice(&slot.to_le_bytes());
            data.extend_from_slice(hash);
        }

        let account = Account {
            lamports: 1_000_000,
            data,
            owner: SYSVAR_OWNER_PUBKEY,
            executable: false,
            rent_epoch: 0,
        };
        self.svm
            .set_account(SYSVAR_SLOT_HASHES_PUBKEY, account)
            .unwrap();
    }

    pub fn send_tx(
        &mut self,
        payer: &Keypair,
        ix: Instruction,
        signers: &[&Keypair],
    ) -> std::result::Result<u64, u32> {
        let blockhash = self.svm.latest_blockhash();
        let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
        let mut all_signers = vec![payer];
        for s in signers {
            if s.pubkey() != payer.pubkey() {
                all_signers.push(s);
            }
        }

        let tx =
            VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &all_signers).unwrap();
        let res = self.svm.send_transaction(tx);
        self.svm.expire_blockhash();
        match res {
            Ok(meta) => Ok(meta.compute_units_consumed),
            Err(e) => {
                let err_str = format!("{:?}", e);
                if let Some(pos) = err_str.find("Custom(") {
                    let rest = &err_str[pos + 7..];
                    if let Some(end) = rest.find(')') {
                        if let Ok(code) = rest[..end].parse::<u32>() {
                            return Err(code);
                        }
                    }
                }
                if let Some(pos) = err_str.find("custom program error: 0x") {
                    let rest = &err_str[pos + 25..];
                    let hex_str: String =
                        rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                    if let Ok(code) = u32::from_str_radix(&hex_str, 16) {
                        return Err(code);
                    }
                }
                panic!("Failed transaction with unparsed error: {:?}", err_str);
            }
        }
    }

    pub fn circle_pda(&self, organizer: &Pubkey, circle_id: u64) -> (Pubkey, u8) {
        Pubkey::find_program_address(
            &[SEED_CIRCLE, organizer.as_ref(), &circle_id.to_le_bytes()],
            &self.program_id,
        )
    }

    pub fn vault_pda(&self, circle: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[SEED_VAULT, circle.as_ref()], &self.program_id)
    }

    pub fn member_pda(&self, circle: &Pubkey, wallet: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(
            &[SEED_MEMBER, circle.as_ref(), wallet.as_ref()],
            &self.program_id,
        )
    }

    pub fn round_pda(&self, circle: &Pubkey, round_number: u8) -> (Pubkey, u8) {
        Pubkey::find_program_address(
            &[SEED_ROUND, circle.as_ref(), &[round_number]],
            &self.program_id,
        )
    }

    pub fn invite_pda(&self, circle: &Pubkey, invitee: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(
            &[SEED_INVITE, circle.as_ref(), invitee.as_ref()],
            &self.program_id,
        )
    }

    pub fn get_circle(&self, circle_pda: &Pubkey) -> Circle {
        let acc = self.svm.get_account(circle_pda).unwrap();
        let mut data: &[u8] = &acc.data;
        Circle::try_deserialize(&mut data).unwrap()
    }

    pub fn get_round(&self, round_pda: &Pubkey) -> Round {
        let acc = self.svm.get_account(round_pda).unwrap();
        let mut data: &[u8] = &acc.data;
        Round::try_deserialize(&mut data).unwrap()
    }

    pub fn get_member(&self, member_pda: &Pubkey) -> Member {
        let acc = self.svm.get_account(member_pda).unwrap();
        let mut data: &[u8] = &acc.data;
        Member::try_deserialize(&mut data).unwrap()
    }

    pub fn assert_invariants(
        &self,
        circle_pda: &Pubkey,
        rounds: &[Pubkey],
        members: &[Pubkey],
        prev_defaulted_mask: u64,
    ) {
        let c = self.get_circle(circle_pda);
        let vault_bal = self.token_balance(&c.vault);

        // INV-01: vault.amount >= bonds_held + pot_held
        assert!(
            vault_bal >= c.bonds_held + c.pot_held,
            "INV-01 violated: vault {} < bonds {} + pot {}",
            vault_bal,
            c.bonds_held,
            c.pot_held
        );

        // INV-03: popcount(joined_mask) <= max_members; Active/Completed => joined_mask == full(N)
        assert!(c.joined_mask.count_ones() <= c.max_members as u32);
        if matches!(c.status, CircleStatus::Active | CircleStatus::Completed) {
            assert_eq!(c.joined_mask, full_mask(c.max_members));
        }

        // INV-04: won_mask ⊆ joined_mask; popcount(won_mask) == rounds in Drawn/PaidOut
        assert_eq!(c.won_mask & !c.joined_mask, 0);

        let round_states: Vec<Round> = rounds.iter().map(|p| self.get_round(p)).collect();
        let drawn_or_paid = round_states
            .iter()
            .filter(|r| matches!(r.status, RoundStatus::Drawn | RoundStatus::PaidOut))
            .count();
        assert_eq!(c.won_mask.count_ones() as usize, drawn_or_paid);

        // INV-05: defaulted_mask is monotonic
        assert_eq!(prev_defaulted_mask & !c.defaulted_mask, 0);

        for r in &round_states {
            // INV-06: paid_mask ∩ covered_mask = ∅, both ⊆ expected_mask
            assert_eq!(r.paid_mask & r.covered_mask, 0);
            assert_eq!((r.paid_mask | r.covered_mask) & !r.expected_mask, 0);

            // INV-07: round.collected <= popcount(expected_mask) * C
            assert!(r.collected <= (r.expected_mask.count_ones() as u64) * c.contribution);

            // INV-12: After PaidOut: round.pot == round.collected <= N*C
            if r.status == RoundStatus::PaidOut {
                assert_eq!(r.pot, r.collected);
            }
        }

        // INV-08: sum(member.bond_remaining) == circle.bonds_held
        let member_states: Vec<Member> = members
            .iter()
            .filter_map(|p| {
                self.svm.get_account(p).map(|acc| {
                    let mut data: &[u8] = &acc.data;
                    Member::try_deserialize(&mut data).unwrap()
                })
            })
            .collect();
        let sum_bonds: u64 = member_states.iter().map(|m| m.bond_remaining).sum();
        assert_eq!(sum_bonds, c.bonds_held);

        // INV-10: Rounds < current_round are PaidOut
        for r in round_states.iter().filter(|r| r.number < c.current_round) {
            assert_eq!(r.status, RoundStatus::PaidOut);
        }
    }
}
