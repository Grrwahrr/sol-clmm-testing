use crate::helpers::MY_PROGRAM_ID;
use clmm_interface::state::config::CONFIG_SEED;
use solana_program_test::ProgramTestContext;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signer::Signer;
use solana_sdk::transaction::Transaction;

/// Initializes the main config account for the CLMM program in a test context.
///
/// This function simulates the on-chain `initialize` instruction used to set up the config state,
/// including authorities and default fee parameters. It verifies the successful initialization
/// by unpacking and asserting the config values.
///
/// # Arguments
/// * `ctx` - Mutable reference to the test environment (`ProgramTestContext`).
/// * `admin_authority` - Public key of the admin authority.
/// * `fee_authority` - Public key of the authority allowed to update fees.
/// * `default_fee` - Initial default swap fee (basis points or fixed-point depending on SDK logic).
/// * `default_protocol_fee` - Initial default protocol fee (same unit as `default_fee`).
///
/// # Returns
/// The public key of the initialized config account.
pub async fn create_config(
    ctx: &mut ProgramTestContext,
    admin_authority: &Pubkey,
    fee_authority: &Pubkey,
    default_fee: u16,
    default_protocol_fee: u16,
) -> Pubkey {
    // Use the test context payer as the pool creation authority.
    let pool_creation_authority = ctx.payer.pubkey();

    // Derive the PDA (Program Derived Address) for the config account using the config seed.
    let (config, _bump_config) = Pubkey::find_program_address(&[CONFIG_SEED], &MY_PROGRAM_ID);

    // Construct the CLMM `initialize` instruction using the SDK.
    let initialize_ix = clmm_sdk::instruction::initialize_ix(
        &MY_PROGRAM_ID,
        &ctx.payer.pubkey(),      // Funding payer
        &config,                  // PDA for config
        &admin_authority,         // Admin authority
        &pool_creation_authority, // Authority allowed to create pools
        &fee_authority,           // Authority allowed to change fee params
        default_fee,              // Initial default fee
        default_protocol_fee,     // Initial protocol fee
    )
    .unwrap();

    // Package the instruction into a transaction.
    let tx = Transaction::new_signed_with_payer(
        &vec![initialize_ix],
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer],
        ctx.last_blockhash,
    );

    // Submit the transaction to the test validator.
    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("Config creation failed");

    // Fetch the account to verify it was created.
    let config_account = ctx.banks_client.get_account(config).await.unwrap();
    assert!(config_account.is_some(), "Config account was not created.");

    // Unpack and deserialize the config state data using the SDK.
    let config_data = clmm_sdk::state::config::unpack(&config_account.unwrap().data);
    assert!(config_data.is_some(), "Failed to unpack config account data.");

    let cfg = config_data.unwrap();

    // Validate that the stored values match what we initialized.
    assert_eq!(cfg.admin_authority, *admin_authority);
    assert_eq!(cfg.pool_creation_authority, Some(pool_creation_authority));
    assert_eq!(cfg.fee_authority, *fee_authority);
    assert_eq!(cfg.default_fee, default_fee);
    assert_eq!(cfg.default_protocol_fee, default_protocol_fee);

    config
}
