//! Shared helpers for the mpl-system-extras program tests.
//!
//! These tests used to live in `programs/system-extras/tests` and linked the
//! program crate (solana-program 1.18) on solana-program-test 1.18, which
//! cannot load an SBPF v3 build. This crate does not link the program: the
//! instructions below mirror `programs/system-extras/src/instruction.rs`
//! (program ID, Borsh instruction data and account metas), and the program
//! binary is loaded from SBF_OUT_DIR.
#![allow(dead_code)]

use solana_program_test::{BanksClientError, ProgramTest, ProgramTestContext};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    rent::Rent,
    signature::Signer,
    transaction::Transaction,
};
use solana_system_interface::{instruction as system_instruction, program as system_program};

/// The mpl-system-extras program ID (`declare_id!` in the program's lib.rs).
pub const PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("SysExL2WDyJi9aRZrXorrjHJut3JwHQ7R9bTyctbNNG");

/// The SPL Token program ID.
pub const SPL_TOKEN_ID: Pubkey =
    Pubkey::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

/// The `SystemExtrasInstruction` variants, Borsh-encoded as the program
/// expects them: a one-byte variant index followed by the variant's fields.
pub enum SystemExtrasInstruction {
    CreateAccountWithRent { space: u64, program_id: Pubkey },
    TransferAllSol,
}

impl SystemExtrasInstruction {
    pub fn data(&self) -> Vec<u8> {
        match self {
            Self::CreateAccountWithRent { space, program_id } => {
                let mut data = vec![0];
                data.extend_from_slice(&space.to_le_bytes());
                data.extend_from_slice(program_id.as_ref());
                data
            }
            Self::TransferAllSol => vec![1],
        }
    }
}

pub fn create_account_with_rent_instruction(
    payer: &Pubkey,
    new_account: &Pubkey,
    space: u64,
    program_id: Pubkey,
) -> Instruction {
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(*new_account, true),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data: SystemExtrasInstruction::CreateAccountWithRent { space, program_id }.data(),
    }
}

pub fn transfer_all_sol_instruction(source: &Pubkey, destination: &Pubkey) -> Instruction {
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*source, true),
            AccountMeta::new(*destination, false),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data: SystemExtrasInstruction::TransferAllSol.data(),
    }
}

pub fn program_test() -> ProgramTest {
    ProgramTest::new("mpl_system_extras", PROGRAM_ID, None)
}

pub async fn send_transaction(
    context: &mut ProgramTestContext,
    transaction: Transaction,
) -> Result<(), BanksClientError> {
    context.banks_client.process_transaction(transaction).await
}

pub async fn airdrop(context: &mut ProgramTestContext, receiver: &Pubkey, amount: u64) {
    let transaction = Transaction::new_signed_with_payer(
        &[system_instruction::transfer(
            &context.payer.pubkey(),
            receiver,
            amount,
        )],
        Some(&context.payer.pubkey()),
        &[&context.payer],
        context.last_blockhash,
    );

    send_transaction(context, transaction).await.unwrap()
}

pub async fn get_account(context: &mut ProgramTestContext, pubkey: &Pubkey) -> Account {
    context
        .banks_client
        .get_account(*pubkey)
        .await
        .expect("account not found")
        .expect("account empty")
}

pub async fn get_balance(context: &mut ProgramTestContext, pubkey: &Pubkey) -> u64 {
    let account = context
        .banks_client
        .get_account(*pubkey)
        .await
        .expect("account not found");

    match account {
        Some(account) => account.lamports,
        None => 0,
    }
}

pub async fn get_rent(context: &mut ProgramTestContext) -> Rent {
    context.banks_client.get_rent().await.unwrap()
}
