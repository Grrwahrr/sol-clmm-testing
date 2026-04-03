use crate::helpers::token::TokenConf;
use crate::helpers::MY_PROGRAM_ID;
use clmm_interface::state::bin_span::BIN_SEED;
use clmm_interface::state::position::Position;
use clmm_interface::state::RawType;
use clmm_interface::utils::{bin_span_index, BINS_PER_SPAN};
use clmm_sdk::state::position::PositionData;
use solana_program_test::ProgramTestContext;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::system_instruction;
use solana_sdk::transaction::Transaction;

/// Creates and initializes a CLMM position account within a given pool in the test environment.
///
/// This function simulates the on-chain logic for opening a new position within a CLMM pool,
/// setting the tick bounds and initial liquidity. It verifies the position's initialization by
/// unpacking the resulting account and checking its contents.
///
/// # Arguments
/// * `ctx` - Mutable reference to the `ProgramTestContext`.
/// * `config` - Public key of the CLMM config account.
/// * `pool` - Public key of the target CLMM pool.
/// * `mint_token_a` - Mint of token A (used for deterministic PDA ordering or validation).
/// * `mint_token_b` - Mint of token B.
/// * `tick_lower_index` - Lower tick boundary for the position.
/// * `tick_upper_index` - Upper tick boundary for the position.
/// * `liquidity` - Initial liquidity to be added to the position.
///
/// # Returns
/// Public key of the newly created position account.
pub async fn create_position(
    ctx: &mut ProgramTestContext,
    user: &Keypair,
    pool: &Pubkey,
    token_a: &TokenConf,
    token_b: &TokenConf,
    user_token_a: &Pubkey,
    user_token_b: &Pubkey,
    vault_token_a: &Pubkey,
    vault_token_b: &Pubkey,
    amount_a_max: u64,
    amount_b_max: u64,
    bin_id_lower: i32,
    slippage_bps: u16,
    distribution: Vec<u16>,
) -> Pubkey {
    // Generate a new keypair for the position account.
    let position = Keypair::new();

    // Store expected number of bins so we can verify data later
    let bin_num = distribution.len() as i32;

    // Determine the size of the position account and calculate rent-exemption.
    let position_size = Position::LEN;
    let rent = ctx.banks_client.get_rent().await.unwrap();

    // Derive the PDA for the bin span account based on the seed, pool and offset.
    let bin_span_index_0 = bin_span_index(bin_id_lower);
    let bin_span_index_1 = bin_span_index_0 + BINS_PER_SPAN as i32;
    let (bin_span_0, _bump_bin) = Pubkey::find_program_address(
        &[BIN_SEED, &pool.to_bytes(), &bin_span_index_0.to_le_bytes()],
        &MY_PROGRAM_ID,
    );
    let (bin_span_1, _bump_bin) = Pubkey::find_program_address(
        &[BIN_SEED, &pool.to_bytes(), &bin_span_index_1.to_le_bytes()],
        &MY_PROGRAM_ID,
    );

    // Prepare instructions:
    // 1. Create a new account to store the position data.
    // 2. Make sure the 1st `BinSpan` exists
    // 3. Make sure the 2nd `BinSpan` exists
    // 4. Initialize the position via the CLMM program.
    let instructions = vec![
        system_instruction::create_account(
            &ctx.payer.pubkey(), // Funding account
            &position.pubkey(),  // New position account
            rent.minimum_balance(position_size),
            position_size as u64,
            &MY_PROGRAM_ID, // Owner program
        ),
        clmm_sdk::instruction::ensure_bin_span_ix(
            &MY_PROGRAM_ID,
            &ctx.payer.pubkey(),
            pool,
            &bin_span_0,
            bin_span_index_0,
        )
        .unwrap(),
        clmm_sdk::instruction::ensure_bin_span_ix(
            &MY_PROGRAM_ID,
            &ctx.payer.pubkey(),
            pool,
            &bin_span_1,
            bin_span_index_1,
        )
        .unwrap(),
        clmm_sdk::instruction::initialize_position_ix(
            &MY_PROGRAM_ID,
            &user.pubkey(),     // Payer and owner of the position
            pool,               // Pool the position is associated with
            &position.pubkey(), // New position account
            &token_a.key,       // Token A Mint
            &token_b.key,       // Token B Mint
            user_token_a,       // Token A User Account
            user_token_b,       // Token B User Account
            vault_token_a,      // Token A Vault Account
            vault_token_b,      // Token B Vault Account
            &token_a.program,   // Token A Program Account
            &token_b.program,   // Token B Program Account
            amount_a_max,       // Max amount of token A to deposit
            amount_b_max,       // Max amount of token B to deposit
            bin_id_lower,       // Lowest bin for liquidity allocation
            slippage_bps,       // Maximum slippage to allow
            distribution,       // Token amount is basis points for each bin
            vec![&bin_span_0, &bin_span_1],
        )
        .unwrap(),
    ];

    // Sign and send the transaction.
    let tx = Transaction::new_signed_with_payer(
        &instructions,
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer, &user, &position], // User has to sign creation of position, token transfers
        ctx.last_blockhash,
    );
    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("Position creation failed");

    // Fetch the on-chain position account.
    let position_account = ctx.banks_client.get_account(position.pubkey()).await.unwrap();
    assert!(
        position_account.is_some(),
        "Position account not found after initialization."
    );

    // Deserialize and verify the position data.
    let position_data = clmm_sdk::state::position::unpack(&position_account.unwrap().data);
    assert!(position_data.is_some(), "Failed to unpack position data.");

    let position_data = position_data.unwrap();

    // Validate that all fields were set correctly during initialization.
    println!("- Checking position data -");
    assert_eq!(position_data.pool, *pool);
    assert_eq!(position_data.owner, user.pubkey());
    assert_eq!(position_data.bin_id_lower, bin_id_lower);
    assert_eq!(position_data.bin_num, bin_num);
    // assert_eq!(position_data.last_fee_per_liquidity_a, [0u64; 50]); TODO
    // assert_eq!(position_data.last_fee_per_liquidity_b, [0u64; 50]); TODO

    position.pubkey()
}

pub async fn get_position_data(ctx: &mut ProgramTestContext, position: &Pubkey) -> PositionData {
    let account = ctx.banks_client.get_account(*position).await.unwrap().unwrap();
    clmm_sdk::state::position::unpack(&account.data).unwrap()
}
