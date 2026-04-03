use crate::{get_validated_bin_span, get_validated_pool};
use clmm_interface::error::CLMMError;
use clmm_interface::state::bin_span::{Bin, BinSpan, BIN_SEED};
use clmm_interface::state::{CLMMAccountType, Initializable, RawType};
use clmm_interface::utils::BINS_PER_SPAN;
use clmm_interface::{program, state::load_mut_unchecked};
use core::marker::PhantomData;
use pinocchio::instruction::Signer;
use pinocchio::pubkey::Pubkey;
use pinocchio::{
    account_info::AccountInfo, program_error::ProgramError, pubkey::find_program_address, seeds,
    sysvars::rent::Rent, ProgramResult,
};
use pinocchio_system::instructions::CreateAccount;

#[inline(always)]
pub fn process_ensure_bin_span(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode the instruction data
    let args = EnsureBinSpanData::try_from_bytes(instruction_data)?;
    let start_bin = args.start_bin();

    // Get the relevant accounts
    let [payer, pool, bin_span, _system, rent_sysvar, _remaining @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // If the account exists and has the correct length
    if bin_span.lamports() > 0 {
        // Validate: account ownership & data length & account type
        let bin_span_data = get_validated_bin_span(bin_span)?;

        // Check the `BinSpan` matches the given parameters
        if bin_span_data.pool.eq(pool.key()) && bin_span_data.start_bin_id == start_bin {
            return Ok(());
        }
    }

    // Validate: account ownership & data length & account type -> `Pool` is legit
    let _pool_data = get_validated_pool(pool)?;

    // Validate: this checks the key of the given account to be the rent sysvar
    let rent = unsafe { Rent::from_account_info_unchecked(rent_sysvar)? };

    // Attempt to create the `BinSpan` for the given pool & start_bin
    create_bin_span(payer, pool.key(), rent, bin_span, start_bin)?;

    Ok(())
}

/// Instruction data for the `EnsureBinSpan` instruction.
pub struct EnsureBinSpanData<'a> {
    raw: *const u8,
    _data: PhantomData<&'a [u8]>,
}

impl EnsureBinSpanData<'_> {
    #[inline]
    pub fn try_from_bytes(bytes: &[u8]) -> Result<EnsureBinSpanData, ProgramError> {
        // The minimum expected size of the instruction data
        // - start_bin (4 byte)
        if bytes.len() != 4 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(EnsureBinSpanData {
            raw: bytes.as_ptr(),
            _data: PhantomData,
        })
    }

    #[inline]
    pub fn start_bin(&self) -> i32 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { i32::from_le_bytes(*(self.raw as *const [u8; 4])) }
    }
}

pub fn create_bin_span(
    payer: &AccountInfo,
    pool: &Pubkey,
    rent: &Rent,
    bin_span: &AccountInfo,
    start_bin: i32,
) -> ProgramResult {
    // Make sure `start_bin` is valid
    if start_bin % BINS_PER_SPAN as i32 != 0 {
        return Err(CLMMError::BinIdIsUnaligned.into());
    }

    // Bind bytes
    let start_bin_bytes = start_bin.to_le_bytes();

    // Generate PDA address for the initial `BinSpan`
    let (expected_address, bump) = find_program_address(&[BIN_SEED, pool, &start_bin_bytes], &program::ID);

    // Validate: `BinSpan` account is the expected PDA
    if !bin_span.key().eq(&expected_address) {
        return Err(CLMMError::BinSpanNotExpectedPDA.into());
    }

    // Initial size & balance, signer seeds
    let bin_span_size = BinSpan::LEN;
    let min_balance = rent.minimum_balance(bin_span_size);
    let bump = &[bump];
    let seeds = seeds!(BIN_SEED, pool, &start_bin_bytes, bump);

    // Create the `BinSpan` PDA TODO: could this exist? Checking bin_span_data.is_initialized() below...
    CreateAccount {
        from: payer,
        to: bin_span,
        lamports: min_balance,
        space: bin_span_size as u64,
        owner: &program::ID,
    }
    .invoke_signed(&[Signer::from(&seeds)])?;

    // SAFETY: single mutable borrow to `BinSpan` account data
    let bin_span_data = unsafe { load_mut_unchecked::<BinSpan>(bin_span.borrow_mut_data_unchecked())? };

    // Should be an empty account
    if bin_span_data.is_initialized() {
        return Err(CLMMError::AlreadyInUse.into());
    }

    // Initialize data for the `BinSpan` account
    bin_span_data.account_type = CLMMAccountType::BinSpan as u64;
    bin_span_data.pool = *pool;
    bin_span_data.start_bin_id = start_bin;
    bin_span_data.bins = [Bin::default(); BINS_PER_SPAN];

    Ok(())
}
