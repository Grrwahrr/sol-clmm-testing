//! Instruction types for the CLMM (Concentrated Liquidity Market Maker) program.

use pinocchio::pubkey::Pubkey;

/// All instructions supported by the CLMM program.
#[repr(C)]
#[derive(Clone, Debug, PartialEq, shank::ShankInstruction)]
pub enum CLMMInstruction {
    /// Initializes the global configuration account (a PDA).
    ///
    /// Accounts:
    /// 0. `[writable, signer]` Payer – funds the creation of the config PDA.
    /// 1. `[writable]` Config PDA – stores program-wide settings.
    /// 2. `[]` System program.
    ///
    /// Data:
    /// - `admin_authority` – Pubkey that can perform admin actions.
    /// - `fee_authority` – Pubkey that can set fees.
    /// - `pool_creation_authority` – Pubkey permitted to create pools (or `Pubkey::default()` for public).
    /// - `default_fee` – Default trading fee (in basis points).
    /// - `default_protocol_fee` – Default protocol fee (in basis points).
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, writable, name = "config", desc = "Config PDA")]
    #[account(2, name = "system_program", desc = "System program")]
    Initialize {
        admin_authority: Pubkey,
        fee_authority: Pubkey,
        pool_creation_authority: Pubkey,
        default_fee: u16,
        default_protocol_fee: u16,
    },

    /// Creates and initializes a new liquidity pool.
    ///
    /// Accounts:
    /// 0. `[writable, signer]` Payer – funds account creations.
    /// 1. `[]` Config PDA – program config.
    /// 2. `[writable]` Pool account – holds pool state.
    /// 3. `[writable]` Bin span account – stores bin step info.
    /// 4. `[]` Token A mint.
    /// 5. `[]` Token B mint.
    /// 6. `[writable]` Token A vault – receives deposited A.
    /// 7. `[writable]` Token B vault – receives deposited B.
    /// 8. `[]` Token program for A.
    /// 9. `[]` Token program for B.
    /// 10. `[]` System program.
    /// 11. `[]` Rent sysvar.
    ///
    /// Data:
    /// - `bin_step` – price increment per bin.
    /// - `initial_price` – starting price (A per B).
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, name = "config", desc = "Program config")]
    #[account(2, writable, name = "pool", desc = "Pool account")]
    #[account(3, writable, name = "bin_span", desc = "Bin span account")]
    #[account(4, name = "token_mint_a", desc = "Token A mint")]
    #[account(5, name = "token_mint_b", desc = "Token B mint")]
    #[account(6, writable, name = "token_vault_a", desc = "Token A vault")]
    #[account(7, writable, name = "token_vault_b", desc = "Token B vault")]
    #[account(8, name = "token_program_a", desc = "Token A program")]
    #[account(9, name = "token_program_b", desc = "Token B program")]
    #[account(10, name = "system_program", desc = "System program")]
    #[account(11, name = "rent", desc = "Rent sysvar")]
    InitializePool {
        bin_step: u16,
        initial_price: f64,
    },

    /// Opens a new liquidity position in a pool.
    ///
    /// Accounts:
    /// 0. `[writable, signer]` Payer – funds creation of position.
    /// 1. `[writable]` Pool – the target pool.
    /// 2. `[writable]` Position – stores position state.
    /// 3. `[]` Token A mint.
    /// 4. `[]` Token B mint.
    /// 5. `[writable]` User token A account – to debit A.
    /// 6. `[writable]` User token B account – to debit B.
    /// 7. `[writable]` Vault token A – to credit A.
    /// 8. `[writable]` Vault token B – to credit B.
    /// 9. `[]` Token program for A.
    /// 10. `[]` Token program for B.
    /// 11. `[]` System program.
    /// 12. `[]` Rent sysvar.
    /// 13. `[writable]` Bin span 0 – must exist for this pool.
    /// 14. `[writable]` Bin span 1 (optional) – next span if needed.
    ///
    /// Data:
    /// - `amount_a_max` – max A user is willing to deposit.
    /// - `amount_b_max` – max B user is willing to deposit.
    /// - `bin_id_lower` – index of the first bin.
    /// - `bin_num` – number of consecutive bins.
    /// - `slippage_bps` – max allowed slippage in bps.
    /// - `distribution` – weights across bins (sum = 10000).
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, writable, name = "pool", desc = "Pool account")]
    #[account(2, writable, name = "position", desc = "Position account")]
    #[account(3, name = "mint_token_a", desc = "Token A mint")]
    #[account(4, name = "mint_token_b", desc = "Token B mint")]
    #[account(5, writable, name = "user_token_a", desc = "User token A account")]
    #[account(6, writable, name = "user_token_b", desc = "User token B account")]
    #[account(7, writable, name = "vault_token_a", desc = "Vault token A account")]
    #[account(8, writable, name = "vault_token_b", desc = "Vault token B account")]
    #[account(9, name = "token_program_a", desc = "Token A program")]
    #[account(10, name = "token_program_b", desc = "Token B program")]
    #[account(11, name = "system_program", desc = "System program")]
    #[account(12, name = "rent", desc = "Rent sysvar")]
    #[account(13, writable, name = "bin_span_0", desc = "Bin span account 0")]
    InitializePosition {
        amount_a_max: u64,
        amount_b_max: u64,
        bin_id_lower: i32,
        bin_num: i32,
        slippage_bps: u16,
        distribution: Vec<u16>,
    },

    /// Ensures a `BinSpan` account exists for a given start bin.
    ///
    /// Accounts:
    /// 0. `[writable, signer]` Payer – funds creation if missing.
    /// 1. `[]` Pool – the pool to extend.
    /// 2. `[writable]` Bin span – the span account.
    /// 3. `[]` System program.
    /// 4. `[]` Rent sysvar.
    ///
    /// Data:
    /// - `start_bin` – index of the bin span to initialize.
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, name = "pool", desc = "Pool account")]
    #[account(2, writable, name = "bin_span", desc = "Bin span account")]
    #[account(3, name = "system_program", desc = "System program")]
    #[account(4, name = "rent", desc = "Rent sysvar")]
    EnsureBinSpan {
        start_bin: i32,
    },

    /// Adds liquidity to an existing position.
    ///
    /// Accounts:
    /// 0. `[writable, signer]` Payer – funds account creations.
    /// 1. `[]` Pool – the target pool.
    /// 2. `[writable]` Position – stores position state.
    /// 3. `[]` Token A mint.
    /// 4. `[]` Token B mint.
    /// 5. `[writable]` Vault token A – to credit A.
    /// 6. `[writable]` Vault token B – to credit B.
    /// 7. `[writable]` User token A account – to debit A.
    /// 8. `[writable]` User token B account – to debit B.
    /// 9. `[]` Token program for A.
    /// 10. `[]` Token program for B.
    /// 11. `[writable]` Bin span 0 – must exist for this pool.
    ///
    /// Data:
    /// - `liquidity` – amount of LP tokens to mint.
    /// - `amount_a_max` – max A to deposit.
    /// - `amount_b_max` – max B to deposit.
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, name = "pool", desc = "Pool account")]
    #[account(2, writable, name = "position", desc = "Position account")]
    #[account(3, name = "mint_token_a", desc = "Token A mint")]
    #[account(4, name = "mint_token_b", desc = "Token B mint")]
    #[account(5, writable, name = "vault_token_a", desc = "Vault token A account")]
    #[account(6, writable, name = "vault_token_b", desc = "Vault token B account")]
    #[account(7, writable, name = "user_token_a", desc = "User token A account")]
    #[account(8, writable, name = "user_token_b", desc = "User token B account")]
    #[account(9, name = "token_program_a", desc = "Token A program")]
    #[account(10, name = "token_program_b", desc = "Token B program")]
    #[account(11, writable, name = "bin_span_0", desc = "Bin span account 0")]
    AddLiquidity {
        liquidity: u128,
        amount_a_max: u64,
        amount_b_max: u64,
    },

    /// Removes liquidity from an existing position.
    ///
    /// Accounts:
    /// 0. `[writable, signer]` Payer – funds account creations.
    /// 1. `[]` Pool – the target pool.
    /// 2. `[writable]` Position – stores position state.
    /// 3. `[]` Token A mint.
    /// 4. `[]` Token B mint.
    /// 5. `[writable]` Vault token A – to debit A.
    /// 6. `[writable]` Vault token B – to debit B.
    /// 7. `[writable]` User token A account – to credit A.
    /// 8. `[writable]` User token B account – to credit B.
    /// 9. `[]` Token program for A.
    /// 10. `[]` Token program for B.
    /// 11. `[writable]` Bin span 0 – must exist for this pool.
    ///
    /// Data:
    /// - `liquidity` – amount of LP tokens to burn.
    /// - `amount_a_min` – min A to receive.
    /// - `amount_b_min` – min B to receive.
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, name = "pool", desc = "Pool account")]
    #[account(2, writable, name = "position", desc = "Position account")]
    #[account(3, name = "mint_token_a", desc = "Token A mint")]
    #[account(4, name = "mint_token_b", desc = "Token B mint")]
    #[account(5, writable, name = "vault_token_a", desc = "Vault token A account")]
    #[account(6, writable, name = "vault_token_b", desc = "Vault token B account")]
    #[account(7, writable, name = "user_token_a", desc = "User token A account")]
    #[account(8, writable, name = "user_token_b", desc = "User token B account")]
    #[account(9, name = "token_program_a", desc = "Token A program")]
    #[account(10, name = "token_program_b", desc = "Token B program")]
    #[account(11, writable, name = "bin_span_0", desc = "Bin span account 0")]
    RemoveLiquidity {
        liquidity: u128,
        amount_a_min: u64,
        amount_b_min: u64,
    },

    /// Closes a position and reclaims rent.
    ///
    /// Accounts:
    /// - Position account (writable).
    /// - Recipient of leftover lamports (signer).
    ClosePosition {},

    /// Swaps between token A and B in the pool.
    ///
    /// Accounts:
    /// 0. `[writable, signer]` Payer – covers potential rent.
    /// 1. `[writable]` Pool.
    /// 2. `[]` Input token mint.
    /// 3. `[]` Output token mint.
    /// 4. `[writable]` Input vault – debited.
    /// 5. `[writable]` Output vault – credited.
    /// 6. `[writable]` User input token account.
    /// 7. `[writable]` User output token account.
    /// 8. `[]` Token program for input.
    /// 9. `[]` Token program for output.
    ///
    /// Data:
    /// - `amount_in` – amount of input token to swap.
    /// - `amount_out_min` – minimum acceptable output amount.
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, writable, name = "pool", desc = "Pool account")]
    #[account(2, name = "mint_in", desc = "Input token mint")]
    #[account(3, name = "mint_out", desc = "Output token mint")]
    #[account(4, writable, name = "vault_token_in", desc = "Input token vault")]
    #[account(5, writable, name = "vault_token_out", desc = "Output token vault")]
    #[account(6, writable, name = "user_token_in", desc = "User's input token account")]
    #[account(7, writable, name = "user_token_out", desc = "User's output token account")]
    #[account(8, name = "token_program_in", desc = "Input token program")]
    #[account(9, name = "token_program_out", desc = "Output token program")]
    Swap {
        amount_in: u64,
        amount_out_min: u64,
    },

    SwapViaRoute {},
    CompoundPosition {},
    HarvestPosition {},
    RebalancePosition {},

    /// Updates the trading fee on a specific pool.
    ///
    /// Accounts: signed authority must match `fee_authority` stored in the config.
    /// 0. `[writable, signer]` Payer – transaction fee payer. Must be the `fee_authority` on the config.
    /// 1. `[]` Config – program configuration account.
    /// 2. `[writable]` Pool – the target pool.
    ///
    /// Data:
    /// - `fee_bps` – new fee in basis points.
    #[account(0, writable, signer, name = "payer", desc = "Payer account")]
    #[account(1, name = "config", desc = "Config account")]
    #[account(2, writable, name = "pool", desc = "Pool account")]
    SetFee {
        fee_bps: u16,
    },

    /// Proposes a new admin authority for the program.
    ///
    /// Accounts: caller must be current `admin_authority`.
    ///
    /// Data:
    /// - `new_admin` – Pubkey of the proposed admin.
    ProposeAdmin {
        new_admin: Pubkey,
    },

    /// Accepts the admin role, finalizing a `ProposeAdmin` call.
    ///
    /// Accounts: caller must be the proposed `new_admin`.
    AcceptAdmin {},

    /// Updates the fee receiver address on a pool.
    ///
    /// Accounts: must be signed by current `admin_authority`.
    ///
    /// Data:
    /// - `fee_receiver` – Pubkey to receive protocol fees.
    UpdateFeeReceiver {
        fee_receiver: Pubkey,
    },
}

impl CLMMInstruction {
    /// Returns the unique instruction identifier byte for each variant.
    pub fn ix_id(&self) -> u8 {
        match self {
            CLMMInstruction::Initialize { .. } => 0,
            CLMMInstruction::InitializePool { .. } => 1,
            CLMMInstruction::InitializePosition { .. } => 2,
            CLMMInstruction::EnsureBinSpan { .. } => 3,
            CLMMInstruction::AddLiquidity { .. } => 4,
            CLMMInstruction::RemoveLiquidity { .. } => 5,
            CLMMInstruction::ClosePosition { .. } => 6,
            CLMMInstruction::Swap { .. } => 7,
            CLMMInstruction::SwapViaRoute { .. } => 8,
            CLMMInstruction::CompoundPosition { .. } => 9,
            CLMMInstruction::HarvestPosition { .. } => 10,
            CLMMInstruction::RebalancePosition { .. } => 11,
            CLMMInstruction::ProposeAdmin { .. } => 200,
            CLMMInstruction::AcceptAdmin { .. } => 201,
            CLMMInstruction::SetFee { .. } => 205,
            CLMMInstruction::UpdateFeeReceiver { .. } => 206,
        }
    }
}
