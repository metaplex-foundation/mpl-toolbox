//! Shared helpers for the mpl-token-extras program tests.
//!
//! These tests used to live in `programs/token-extras/tests` and linked the
//! program crate (solana-program 1.18, spl-token 3.x and
//! spl-associated-token-account 1.x) on solana-program-test 1.18, which cannot
//! load an SBPF v3 build. This crate links none of them: the instruction below mirrors
//! `programs/token-extras/src/instruction.rs` (program ID, Borsh instruction
//! data and account metas), and the few SPL Token / Associated Token pieces the
//! tests need (IDs, ATA derivation, `InitializeMint`, `InitializeAccount`,
//! `Create` and the token account layout) are reimplemented here. The program
//! binary is loaded from SBF_OUT_DIR; SPL Token and Associated Token are built
//! into solana-program-test.
#![allow(dead_code)]

use solana_program_test::{BanksClientError, ProgramTest, ProgramTestContext};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    rent::Rent,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use solana_system_interface::{instruction as system_instruction, program as system_program};

/// The mpl-token-extras program ID (`declare_id!` in the program's lib.rs).
pub const PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("TokExjvjJmhKaRBShsBAsbSvEWMA1AgUNK7ps4SAc2p");

/// The SPL Token program ID.
pub const SPL_TOKEN_ID: Pubkey =
    Pubkey::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

/// The SPL Associated Token Account program ID.
pub const SPL_ATA_ID: Pubkey =
    Pubkey::from_str_const("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

/// The Rent sysvar ID.
pub const SYSVAR_RENT_ID: Pubkey =
    Pubkey::from_str_const("SysvarRent111111111111111111111111111111111");

/// `spl_token::state::Mint::LEN`.
pub const MINT_LEN: usize = 82;

/// `spl_token::state::Account::LEN`.
pub const TOKEN_ACCOUNT_LEN: usize = 165;

/// The `TokenExtrasInstruction` variants, Borsh-encoded as the program expects
/// them: a one-byte variant index (the only variant has no fields).
pub enum TokenExtrasInstruction {
    CreateTokenIfMissing,
}

impl TokenExtrasInstruction {
    pub fn data(&self) -> Vec<u8> {
        match self {
            Self::CreateTokenIfMissing => vec![0],
        }
    }
}

pub fn create_token_if_missing_instruction(
    payer: &Pubkey,
    token: &Pubkey,
    mint: &Pubkey,
    owner: &Pubkey,
    ata: &Pubkey,
) -> Instruction {
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new_readonly(*token, false),
            AccountMeta::new_readonly(*mint, false),
            AccountMeta::new_readonly(*owner, false),
            AccountMeta::new(*ata, false),
            AccountMeta::new_readonly(system_program::ID, false),
            AccountMeta::new_readonly(SPL_TOKEN_ID, false),
            AccountMeta::new_readonly(SPL_ATA_ID, false),
        ],
        data: TokenExtrasInstruction::CreateTokenIfMissing.data(),
    }
}

/// `spl_associated_token_account::get_associated_token_address`.
pub fn get_associated_token_address(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[owner.as_ref(), SPL_TOKEN_ID.as_ref(), mint.as_ref()],
        &SPL_ATA_ID,
    )
    .0
}

/// `spl_associated_token_account::instruction::create_associated_token_account`.
pub fn create_associated_token_account(
    payer: &Pubkey,
    owner: &Pubkey,
    mint: &Pubkey,
    token_program: &Pubkey,
) -> Instruction {
    Instruction {
        program_id: SPL_ATA_ID,
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(get_associated_token_address(owner, mint), false),
            AccountMeta::new_readonly(*owner, false),
            AccountMeta::new_readonly(*mint, false),
            AccountMeta::new_readonly(system_program::ID, false),
            AccountMeta::new_readonly(*token_program, false),
        ],
        // AssociatedTokenAccountInstruction::Create.
        data: vec![0],
    }
}

/// `spl_token::instruction::initialize_mint`.
fn initialize_mint(
    mint: &Pubkey,
    mint_authority: &Pubkey,
    freeze_authority: Option<&Pubkey>,
    decimals: u8,
) -> Instruction {
    let mut data = vec![0, decimals];
    data.extend_from_slice(mint_authority.as_ref());
    match freeze_authority {
        Some(freeze_authority) => {
            data.push(1);
            data.extend_from_slice(freeze_authority.as_ref());
        }
        None => data.push(0),
    }
    Instruction {
        program_id: SPL_TOKEN_ID,
        accounts: vec![
            AccountMeta::new(*mint, false),
            AccountMeta::new_readonly(SYSVAR_RENT_ID, false),
        ],
        data,
    }
}

/// `spl_token::instruction::initialize_account`.
fn initialize_account(account: &Pubkey, mint: &Pubkey, owner: &Pubkey) -> Instruction {
    Instruction {
        program_id: SPL_TOKEN_ID,
        accounts: vec![
            AccountMeta::new(*account, false),
            AccountMeta::new_readonly(*mint, false),
            AccountMeta::new_readonly(*owner, false),
            AccountMeta::new_readonly(SYSVAR_RENT_ID, false),
        ],
        data: vec![1],
    }
}

/// The fields of `spl_token::state::Account` the tests read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenAccount {
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
}

impl TokenAccount {
    /// `spl_token::state::Account::unpack`: mint, owner and amount are the
    /// first 72 bytes of the 165-byte account.
    pub fn unpack(data: &[u8]) -> TokenAccount {
        assert_eq!(data.len(), TOKEN_ACCOUNT_LEN, "not a token account");
        TokenAccount {
            mint: Pubkey::try_from(&data[0..32]).unwrap(),
            owner: Pubkey::try_from(&data[32..64]).unwrap(),
            amount: u64::from_le_bytes(data[64..72].try_into().unwrap()),
        }
    }
}

pub fn program_test() -> ProgramTest {
    ProgramTest::new("mpl_token_extras", PROGRAM_ID, None)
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

pub async fn create_mint(
    context: &mut ProgramTestContext,
    mint: &Keypair,
    mint_authority: &Pubkey,
    freeze_authority: Option<&Pubkey>,
) -> Result<(), BanksClientError> {
    let rent = context.banks_client.get_rent().await.unwrap();

    let tx = Transaction::new_signed_with_payer(
        &[
            system_instruction::create_account(
                &context.payer.pubkey(),
                &mint.pubkey(),
                rent.minimum_balance(MINT_LEN),
                MINT_LEN as u64,
                &SPL_TOKEN_ID,
            ),
            initialize_mint(&mint.pubkey(), mint_authority, freeze_authority, 0),
        ],
        Some(&context.payer.pubkey()),
        &[&context.payer, mint],
        context.last_blockhash,
    );

    context.banks_client.process_transaction(tx).await
}

pub async fn create_token(
    context: &mut ProgramTestContext,
    account: &Keypair,
    mint: &Pubkey,
    owner: &Pubkey,
) -> Result<(), BanksClientError> {
    let rent = context.banks_client.get_rent().await.unwrap();

    let tx = Transaction::new_signed_with_payer(
        &[
            system_instruction::create_account(
                &context.payer.pubkey(),
                &account.pubkey(),
                rent.minimum_balance(TOKEN_ACCOUNT_LEN),
                TOKEN_ACCOUNT_LEN as u64,
                &SPL_TOKEN_ID,
            ),
            initialize_account(&account.pubkey(), mint, owner),
        ],
        Some(&context.payer.pubkey()),
        &[&context.payer, account],
        context.last_blockhash,
    );

    context.banks_client.process_transaction(tx).await
}

pub async fn get_token(context: &mut ProgramTestContext, pubkey: &Pubkey) -> TokenAccount {
    let account = get_account(context, pubkey).await;
    TokenAccount::unpack(&account.data)
}
