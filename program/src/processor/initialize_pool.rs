use crate::{check_owned_by_token_program, get_validated_config};
use clmm_interface::state::pool::{Pool, POOL_SEED, POOL_VAULT_SEED};
use clmm_interface::state::{CLMMAccountType, RawType};
use clmm_interface::utils::{bin_span_index, calculate_bin_id_from_price};
use clmm_interface::{
    error::CLMMError,
    program,
    state::{load_mut_unchecked, Initializable},
    TOKEN_ZQD,
};
use core::marker::PhantomData;
use pinocchio::instruction::Signer;
use pinocchio::{
    account_info::AccountInfo, program_error::ProgramError, pubkey::find_program_address, seeds,
    sysvars::rent::Rent, ProgramResult,
};
use pinocchio_system::instructions::CreateAccount;
use pinocchio_token::instructions::InitializeAccount;
use pinocchio_token::state::Mint;

#[inline(always)]
pub fn process_initialize_pool(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode the instruction data
    let args = InitializePoolData::try_from_bytes(instruction_data)?;

    // Get the relevant accounts
    let [payer, config, pool, bin_span, mint_a, mint_b, vault_a, vault_b, token_program_a, token_program_b, _system, rent_sysvar, _remaining @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: check ownership, account type of given config
    let config_data = get_validated_config(config)?;

    // Validate: token_a < token_b
    if mint_a.key() >= mint_b.key() {
        return Err(CLMMError::BadTokenOrder.into());
    }

    // Validate: sender can create pools (Does NOT check payer is_signer, implied by the call to `CreateAccount` below)
    config_data.check_can_create_pool(payer)?;

    // Validate: token_a and token_b are owned by either token program
    // No need to check if these are mint accounts, because we can not create vaults unless they are
    check_owned_by_token_program(mint_a)?;
    check_owned_by_token_program(mint_b)?;

    // Validate: this checks the key of the given account to be the rent sysvar
    let rent = unsafe { Rent::from_account_info_unchecked(rent_sysvar)? };

    // Generate PDA addresses for the token vaults
    let (expected_vault_a, vault_a_bump) =
        find_program_address(&[POOL_VAULT_SEED, mint_a.key()], &program::ID);
    let (expected_vault_b, vault_b_bump) =
        find_program_address(&[POOL_VAULT_SEED, mint_b.key()], &program::ID);

    // Validate: vault accounts are the expected PDAs
    if !vault_a.key().eq(&expected_vault_a) || !vault_b.key().eq(&expected_vault_b) {
        return Err(CLMMError::InvalidVault.into());
    }

    // Create token accounts if necessary
    if vault_a.lamports() == 0 {
        create_vault(
            payer,
            vault_a,
            mint_a,
            rent_sysvar,
            rent,
            token_program_a,
            vault_a_bump,
        )?;
    }
    if vault_b.lamports() == 0 {
        create_vault(
            payer,
            vault_b,
            mint_b,
            rent_sysvar,
            rent,
            token_program_b,
            vault_b_bump,
        )?;
    }

    // Generate PDA address for the pool
    let (expected_address, bump) =
        find_program_address(&[POOL_SEED, mint_a.key(), mint_b.key()], &program::ID);

    // Validate: pool account is the expected PDA
    if !pool.key().eq(&expected_address) {
        return Err(CLMMError::InvalidPoolPDA.into());
    }

    // Initial size & balance, signer seeds
    let pool_size = Pool::LEN;
    let min_balance = rent.minimum_balance(pool_size);
    let bump = &[bump];
    let seeds = seeds!(POOL_SEED, mint_a.key(), mint_b.key(), bump);

    // Create the pool PDA
    CreateAccount {
        from: payer,
        to: pool,
        lamports: min_balance,
        space: pool_size as u64,
        owner: &program::ID,
    }
    .invoke_signed(&[Signer::from(&seeds)])?;

    // SAFETY: single mutable borrow to `pool` account data
    let pool_data = unsafe { load_mut_unchecked::<Pool>(pool.borrow_mut_data_unchecked())? };

    // Should be an empty account
    if pool_data.is_initialized() {
        return Err(CLMMError::AlreadyInUse.into());
    }

    // Get args
    let initial_price = args.initial_price();
    let bin_step = args.bin_step();
    let active_bin_id = calculate_bin_id_from_price(initial_price, bin_step)?;

    // Attempt to read mints
    let mint_data_a = unsafe { Mint::from_account_info_unchecked(mint_a) }?;
    let mint_data_b = unsafe { Mint::from_account_info_unchecked(mint_b) }?;

    // Write data to the pool account
    pool_data.account_type = CLMMAccountType::Pool as u64;
    pool_data.token_mint_a = *mint_a.key();
    pool_data.token_mint_b = *mint_b.key();
    pool_data.token_vault_a = *vault_a.key();
    pool_data.token_vault_b = *vault_b.key();
    pool_data.protocol_fees_token_a = 0;
    pool_data.protocol_fees_token_b = 0;
    pool_data.total_positions = 0;
    pool_data.active_bin_id = active_bin_id;
    pool_data.bin_step = args.bin_step();
    pool_data.fee = config_data.default_fee;
    pool_data.protocol_fee_share = config_data.default_protocol_fee_share;
    pool_data.token_a_decimals = mint_data_a.decimals();
    pool_data.token_b_decimals = mint_data_b.decimals();
    pool_data.vault_a_bump = vault_a_bump;
    pool_data.vault_b_bump = vault_b_bump;

    // Check token decimal difference
    let diff = (pool_data.token_a_decimals as i16 - pool_data.token_b_decimals as i16).abs();
    if diff > 12 {
        return Err(CLMMError::DecimalScalingTooLarge.into());
    }

    // Create initial BinSpan
    crate::processor::ensure_bin_span::create_bin_span(
        payer,
        pool.key(),
        rent,
        bin_span,
        bin_span_index(active_bin_id),
    )?;

    Ok(())
}

/// Instruction data for the `InitializePool` instruction.
pub struct InitializePoolData<'a> {
    raw: *const u8,
    _data: PhantomData<&'a [u8]>,
}

impl InitializePoolData<'_> {
    #[inline]
    pub fn try_from_bytes(bytes: &[u8]) -> Result<InitializePoolData, ProgramError> {
        // The minimum expected size of the instruction data
        // - bin_step (2 byte)
        // - initial_price (8 byte)
        if bytes.len() != 10 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(InitializePoolData {
            raw: bytes.as_ptr(),
            _data: PhantomData,
        })
    }

    #[inline]
    pub fn bin_step(&self) -> u16 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { u16::from_le_bytes(*(self.raw as *const [u8; 2])) }
    }

    #[inline]
    pub fn initial_price(&self) -> f64 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { f64::from_le_bytes(*(self.raw.add(2) as *const [u8; 8])) }
    }
}

fn create_vault<'a>(
    payer: &'a AccountInfo,
    vault: &'a AccountInfo,
    mint: &'a AccountInfo,
    rent_sysvar: &'a AccountInfo,
    rent: &Rent,
    token_program: &'a AccountInfo,
    vault_bump: u8,
) -> ProgramResult {
    if token_program.key().eq(&TOKEN_ZQD) {
        return Err(CLMMError::Token2022NotSupportedPinocchio.into());
    }

    // Create authority info
    let vault_bump = &[vault_bump];
    let seeds = seeds!(POOL_VAULT_SEED, mint.key(), vault_bump);
    let signer = Signer::from(&seeds);
    let signers = &[signer];

    // Rent-exempt balance for a token account (165 bytes)
    let account_size = 165usize;
    let min_balance = rent.minimum_balance(account_size);

    // The vault Pubkey is derived via: find_program_address(&[POOL_VAULT_SEED, mint.key()], &program::ID)
    CreateAccount {
        from: payer,
        to: vault,
        lamports: min_balance,
        space: account_size as u64,
        owner: token_program.key(),
    }
    .invoke_signed(signers)?;

    // Initialize the new account as a token account for the given mint and authority
    InitializeAccount {
        account: vault,
        mint,
        owner: vault, //TODO check: vault account is its own authority
        rent_sysvar,
    }
    .invoke_signed(signers)?;

    Ok(())
}
