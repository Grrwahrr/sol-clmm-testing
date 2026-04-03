use crate::helpers::token::TokenConf;
use crate::helpers::MY_PROGRAM_ID;
use clmm_interface::state::bin_span::BIN_SEED;
use clmm_interface::state::pool::{POOL_SEED, POOL_VAULT_SEED};
use clmm_interface::utils::{bin_span_index, calculate_bin_id_from_price};
use solana_program_test::ProgramTestContext;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signer;
use solana_sdk::transaction::Transaction;

/// Initializes a CLMM pool in the test environment using the provided tokens and initial price.
///
/// This helper function simulates on-chain CLMM pool creation. It constructs the PDA for the pool,
/// sends the `initialize_pool` instruction, then verifies that the pool was correctly created and
/// initialized by asserting its state.
///
/// # Arguments
/// * `ctx` - Mutable reference to the `ProgramTestContext`.
/// * `config` - Public key of the CLMM config account.
/// * `token_a` - Mint address of token A in the pool.
/// * `token_b` - Mint address of token B in the pool.
/// * `sqrt_price_x64` - Initial square root price of token A/token B in Q64.64 format.
///
/// # Returns
/// The public key of the newly created pool account.
pub async fn create_pool(
    ctx: &mut ProgramTestContext,
    config: &Pubkey,
    token_a: &TokenConf,
    token_b: &TokenConf,
    bin_step: u16,
    initial_price: f64,
) -> (Pubkey, Pubkey, Pubkey) {
    // Derive the PDA for the pool account based on the seed and tokens.
    let (pool, _bump_pool) = Pubkey::find_program_address(
        &[POOL_SEED, &token_a.key.to_bytes(), &token_b.key.to_bytes()],
        &MY_PROGRAM_ID,
    );

    // Derive the PDA for the first bin span account based on the seed, pool and offset.
    let bin_id = calculate_bin_id_from_price(initial_price, bin_step).unwrap();
    let bin_span_index = bin_span_index(bin_id);
    let (bin_span, _bump_bin) = Pubkey::find_program_address(
        &[BIN_SEED, &pool.to_bytes(), &bin_span_index.to_le_bytes()],
        &MY_PROGRAM_ID,
    );

    let (vault_a, _) =
        Pubkey::find_program_address(&[POOL_VAULT_SEED, &token_a.key.to_bytes()], &MY_PROGRAM_ID);
    let (vault_b, _) =
        Pubkey::find_program_address(&[POOL_VAULT_SEED, &token_b.key.to_bytes()], &MY_PROGRAM_ID);

    // Construct the `initialize_pool` instruction using the CLMM SDK.
    let initialize_pool_ix = clmm_sdk::instruction::initialize_pool_ix(
        &MY_PROGRAM_ID,
        &ctx.payer.pubkey(), // Transaction fee payer
        config,              // Reference to the config account
        &pool,               // Derived PDA for the pool account
        &bin_span,           // Derived PDA for the pool account
        &token_a.key,        // Token A mint
        &token_b.key,        // Token B mint
        &vault_a,            // Token A vault
        &vault_b,            // Token B vault
        &token_a.program,    // Token A token program
        &token_b.program,    // Token B token program
        bin_step,            // Bin step in basis points
        initial_price,       // Initial price
    )
    .unwrap();

    // Wrap the instruction in a transaction.
    let tx = Transaction::new_signed_with_payer(
        &vec![initialize_pool_ix],
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer],
        ctx.last_blockhash,
    );

    // Submit the transaction to the test environment.
    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("Pool creation failed");

    // Fetch the newly created pool account.
    let pool_account = ctx.banks_client.get_account(pool).await.unwrap();
    assert!(pool_account.is_some(), "Pool account was not created.");

    // Unpack and deserialize the pool state using the SDK.
    let pool_data = clmm_sdk::state::pool::unpack(&pool_account.unwrap().data);
    assert!(pool_data.is_some(), "Failed to unpack pool account data.");

    let pool_data = pool_data.unwrap();

    // Confirm that token mints match expected values.
    assert_eq!(pool_data.token_mint_a, token_a.key);
    assert_eq!(pool_data.token_mint_b, token_b.key);
    assert_eq!(pool_data.total_positions, 0);
    assert_eq!(pool_data.bin_step, bin_step);
    assert_eq!(pool_data.active_bin_id, bin_id);

    (pool, vault_a, vault_b)
}

pub async fn get_active_bin_id(ctx: &mut ProgramTestContext, pool: &Pubkey) -> i32 {
    let pool_account = ctx.banks_client.get_account(*pool).await.unwrap();
    assert!(pool_account.is_some(), "Pool account not found.");

    // Unpack and deserialize the pool state using the SDK.
    let pool_data = clmm_sdk::state::pool::unpack(&pool_account.unwrap().data);
    assert!(pool_data.is_some(), "Failed to unpack pool account data.");

    let pool_data = pool_data.unwrap();

    pool_data.active_bin_id
}
