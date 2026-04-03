use clmm_interface::state::config::CONFIG_SEED;
use clmm_interface::state::{CLMMAccountType, RawType};
use clmm_interface::{
    error::CLMMError,
    program,
    state::{config::Config, load_mut_unchecked, Initializable},
};
use core::marker::PhantomData;
use pinocchio::instruction::Signer;
use pinocchio::{
    account_info::AccountInfo,
    program_error::ProgramError,
    pubkey::find_program_address,
    pubkey::Pubkey,
    seeds,
    sysvars::{rent::Rent, Sysvar},
    ProgramResult,
};
use pinocchio_system::instructions::CreateAccount;

#[inline(always)]
pub fn process_initialize(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode the instruction data
    let args = InitializeData::try_from_bytes(instruction_data)?;

    // Get the relevant accounts
    let [payer, config, _system, _remaining @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Generate PDA address for the config
    let (expected_address, bump) = find_program_address(&[CONFIG_SEED], &program::ID);

    // Validate: config account is the expected PDA
    if !config.key().eq(&expected_address) {
        return Err(ProgramError::InvalidArgument);
    }

    // Initial size & balance, signer seeds
    let config_size = Config::LEN;
    let min_balance = Rent::get()?.minimum_balance(config_size);
    let bump = &[bump];
    let seeds = seeds!(CONFIG_SEED, bump);

    // Create the config PDA
    CreateAccount {
        from: payer,
        to: config,
        lamports: min_balance,
        space: config_size as u64,
        owner: &program::ID,
    }
    .invoke_signed(&[Signer::from(&seeds)])?;

    // SAFETY: single mutable borrow to `config` account data
    let config = unsafe { load_mut_unchecked::<Config>(config.borrow_mut_data_unchecked())? };

    // Should be an empty account
    if config.is_initialized() {
        return Err(CLMMError::AlreadyInUse.into());
    }

    // Write data to the config account
    config.account_type = CLMMAccountType::Config as u64;
    config.admin_authority = *args.admin_authority();
    config.proposed_admin_authority = Pubkey::default();
    config.pool_creation_authority = *args.pool_creation_authority();
    config.fee_authority = *args.fee_authority();
    config.default_fee = args.default_fee();
    config.default_protocol_fee_share = args.default_protocol_fee_share();

    Ok(())
}

/// Instruction data for the `Initialize` instruction.
pub struct InitializeData<'a> {
    raw: *const u8,
    _data: PhantomData<&'a [u8]>,
}

impl InitializeData<'_> {
    #[inline]
    pub fn try_from_bytes(bytes: &[u8]) -> Result<InitializeData, ProgramError> {
        // The minimum expected size of the instruction data
        // - admin_authority (32 byte)
        // - pool_creation_authority (32 bytes)
        // - fee_authority (32 bytes)
        // - default_fee (2 byte)
        // - default_protocol_fee (2 byte)
        if bytes.len() != 100 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(InitializeData {
            raw: bytes.as_ptr(),
            _data: PhantomData,
        })
    }

    #[inline]
    pub fn admin_authority(&self) -> &Pubkey {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { &*(self.raw as *const Pubkey) }
    }

    #[inline]
    pub fn pool_creation_authority(&self) -> &Pubkey {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { &*(self.raw.add(32) as *const Pubkey) }
    }

    #[inline]
    pub fn fee_authority(&self) -> &Pubkey {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { &*(self.raw.add(64) as *const Pubkey) }
    }

    #[inline]
    pub fn default_fee(&self) -> u16 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { u16::from_le_bytes(*(self.raw.add(96) as *const [u8; 2])) }
    }

    #[inline]
    pub fn default_protocol_fee_share(&self) -> u16 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { u16::from_le_bytes(*(self.raw.add(98) as *const [u8; 2])) }
    }
}
