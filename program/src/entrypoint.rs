//! Program entrypoint for the CLMM (Concentrated Liquidity Market Maker) on Solana.
//!
//! This module defines the `process_instruction` function, which is the single
//! entrypoint invoked by the Solana runtime. It dispatches incoming instruction
//! data to the appropriate handler in the `processor` module based on the first
//! byte selector.
//!
//! The `program_entrypoint!` macro generates the external C entrypoint, and
//! `no_allocator!` / `default_panic_handler!` optimize for no dynamic memory
//! allocation and consistent panic behavior.

use crate::processor::admin::{claim_fees::process_claim_fees, set_fee::process_set_fee};
use crate::processor::*;
use pinocchio::{
    account_info::AccountInfo, default_panic_handler, no_allocator, program_entrypoint,
    program_error::ProgramError, pubkey::Pubkey, ProgramResult,
};

program_entrypoint!(process_instruction);
no_allocator!(); // Do not allocate memory.
default_panic_handler!(); // Use the default panic handler.

/// Processes all instructions for the CLMM program.
///
/// The first byte of `instruction_data` is used as a selector to choose which
/// instruction to execute. Remaining bytes are passed to the corresponding
/// `process_*` function in the `processor` module.
///
/// # Parameters
/// - `program_id`: The public key of this program (unused internally).
/// - `accounts`: Slice of account infos required by the instruction.
/// - `instruction_data`: Serialized instruction: `[selector (u8), args...]`.
///
/// # Selector Mapping
/// ```text
/// 0   => Initialize
/// 1   => InitializePool
/// 2   => InitializePosition
/// 3   => EnsureBinSpan
/// 4   => AddLiquidity
/// 5   => RemoveLiquidity
/// 6   => ClosePosition
/// 7   => Swap
/// 8   => SwapViaRoute
/// 200 => ProposeAdmin
/// 201 => AcceptAdmin
/// 202 => ClaimFees
/// _   => InvalidInstructionData
/// ```
///
/// # Errors
/// - `ProgramError::InvalidInstructionData` if selector is missing or unrecognized.
///
/// # Examples
/// ```ignore
/// // Client packs: [0, admin_pubkey, fee_pubkey, ...] and invokes this entrypoint.
/// process_instruction(&program_id, &accounts, &instruction_data)?;
/// ```
#[inline(always)]
pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let (selector, instruction_data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match *selector {
        0 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: Initialize");
            process_initialize(accounts, instruction_data)
        }
        1 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: InitializePool");
            process_initialize_pool(accounts, instruction_data)
        }
        2 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: InitializePosition");
            process_initialize_position(accounts, instruction_data)
        }
        3 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: EnsureBinSpan");
            process_ensure_bin_span(accounts, instruction_data)
        }
        4 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: AddLiquidity");
            process_add_liquidity(accounts, instruction_data)
        }
        5 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: RemoveLiquidity");
            process_remove_liquidity(accounts, instruction_data)
        }
        6 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: ClosePosition");
            process_close_position(accounts, instruction_data)
        }
        7 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: Swap");
            process_swap(accounts, instruction_data)
        }
        8 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: SwapViaRoute");
            // TODO: implement multi-hop swap logic

            pinocchio::msg!("Instruction: 8 SwapViaRoute - Implement Me");
            Ok(())
        }
        9 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: CompoundPosition");
            process_compound_position(accounts, instruction_data)
        }
        10 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: HarvestPosition");
            process_harvest_position(accounts, instruction_data)
        }
        11 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: RebalancePosition");
            process_rebalance_position(accounts, instruction_data)
        }
        200 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: ProposeAdmin");
            process_propose_admin(accounts, instruction_data)
        }
        201 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: AcceptAdmin");
            process_accept_admin(accounts, instruction_data)
        }
        202 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: ClaimFees");
            process_claim_fees(accounts, instruction_data)
        }
        205 => {
            #[cfg(feature = "logging")]
            pinocchio::msg!("Instruction: SetFee");
            process_set_fee(accounts, instruction_data)
        }
        _ => Err(ProgramError::InvalidInstructionData),
    } //TODO split into setup&admin fn via hop + order fn to save CU
}
