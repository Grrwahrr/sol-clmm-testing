#![cfg(feature = "test-sbf")]

mod helpers;

use crate::helpers::add_liquidity::execute_add_liquidity;
use crate::helpers::config::create_config;
use crate::helpers::pool::create_pool;
use crate::helpers::position::create_position;
use crate::helpers::remove_liquidity::execute_remove_liquidity;
use crate::helpers::swap::execute_swap;
use crate::helpers::token::{create_token_keg_mint, create_token_zqd_mint, mint_to_ata};
use helpers::MY_PROGRAM_ID;
use solana_program_test::{tokio, ProgramTest};
use solana_sdk::signature::Keypair;
use solana_sdk::{pubkey::Pubkey, signature::Signer};

#[test_case::test_case(MY_PROGRAM_ID ; "clmm")]
#[tokio::test]
async fn basic_test(_program_id: Pubkey) {
    let mut ctx = ProgramTest::new("clmm", MY_PROGRAM_ID, None)
        .start_with_context()
        .await;

    // Create two mints one TokenKeg, the other TokenZqd (Token2022)
    let mut token_info_a = create_token_keg_mint(&mut ctx, 6).await; //TODO test different decimal amounts
    let mut token_info_b = create_token_keg_mint(&mut ctx, 6).await; //TODO test token2022 support use create_token_zqd_mint

    // Mints need to be ordered for pool creation to work
    if token_info_a.key.to_bytes() > token_info_b.key.to_bytes() {
        (token_info_a, token_info_b) = (token_info_b, token_info_a);
    }

    // Create users
    let user_alice = Keypair::new();
    let user_bambi = Keypair::new();

    // Fund user wallets with 1 SOL each
    helpers::fund_user(&mut ctx, &user_alice.pubkey(), 1_000_000_000).await;
    helpers::fund_user(&mut ctx, &user_bambi.pubkey(), 1_000_000_000).await;

    // Mint tokens to users
    let alice_token_a = mint_to_ata(&mut ctx, &token_info_a, &user_alice.pubkey(), 1_000_000).await;
    let alice_token_b = mint_to_ata(&mut ctx, &token_info_b, &user_alice.pubkey(), 1_000_000).await;
    let bambi_token_a = mint_to_ata(&mut ctx, &token_info_a, &user_bambi.pubkey(), 1_000_000).await;
    let bambi_token_b = mint_to_ata(&mut ctx, &token_info_b, &user_bambi.pubkey(), 1_000_000).await;

    // --- Initialize the program

    // Instruction params
    let cfg_admin_authority = Pubkey::new_unique();
    let cfg_fee_authority = Pubkey::new_unique();
    let cfg_fee = 100;
    let cfg_protocol_fee = 50;

    println!("Basic test: Creating the config");
    let config = create_config(
        &mut ctx,
        &cfg_admin_authority,
        &cfg_fee_authority,
        cfg_fee,
        cfg_protocol_fee,
    )
    .await;

    // --- Initialize a pool

    // Instruction params
    let bin_step = 25; // 25 basis points = 0.25%
    let initial_price = 1.0; // 1:1

    println!("Basic test: Creating a pool");
    let (pool, pool_vault_a, pool_vault_b) = create_pool(
        &mut ctx,
        &config,
        &token_info_a,
        &token_info_b,
        bin_step,
        initial_price,
    )
    .await;

    // --- Initialize a position

    // Instruction params
    let amount_a_max = 10_000_000;
    let amount_b_max = 10_000_000;
    let bin_id_lower = -5;
    let slippage_bps = 5_000; //TODO getting errors with less may be cause pool sets 6 & 6 decimals (hardcoded) instead of 6 & 8 from data above
    let distribution = vec![1_000u16; 10]; // 10 bins with 10% each

    println!("Basic test: Creating a position");
    let position = create_position(
        &mut ctx,
        &user_bambi,
        &pool,
        &token_info_a,
        &token_info_b,
        &bambi_token_a,
        &bambi_token_b,
        &pool_vault_a,
        &pool_vault_b,
        amount_a_max,
        amount_b_max,
        bin_id_lower,
        slippage_bps,
        distribution,
    )
    .await;

    // --- Execute a swap from A to B
    let amount_in = 100_000;
    let amount_out_min = 10_000;

    println!("Basic test: Executing a swap from a to b");
    execute_swap(
        &mut ctx,
        &user_alice,
        &pool,
        &token_info_a,
        &token_info_b,
        &pool_vault_a,
        &pool_vault_b,
        &alice_token_a,
        &alice_token_b,
        amount_in,
        amount_out_min,
    )
    .await;

    // --- Add liquidity to existing position
    println!("Basic test: Adding liquidity to position");
    let liquidity_to_add = 500_000; // Amount of LP tokens to add
    let max_amount_a = 280_000; // Max token A to deposit
    let max_amount_b = 280_000; // Max token B to deposit

    execute_add_liquidity(
        &mut ctx,
        &user_bambi,
        &pool,
        &position,
        &token_info_a,
        &token_info_b,
        &pool_vault_a,
        &pool_vault_b,
        &bambi_token_a,
        &bambi_token_b,
        liquidity_to_add,
        max_amount_a,
        max_amount_b,
    )
    .await;

    // --- Remove liquidity from existing position
    println!("Basic test: Adding liquidity to position");
    let liquidity_to_remove = 500_000; // Amount of LP tokens to remove
    let min_amount_a = 210_000; // Min token A to receive
    let min_amount_b = 210_000; // Min token B to receive

    execute_remove_liquidity(
        &mut ctx,
        &user_bambi,
        &pool,
        &position,
        &token_info_a,
        &token_info_b,
        &pool_vault_a,
        &pool_vault_b,
        &bambi_token_a,
        &bambi_token_b,
        liquidity_to_remove,
        min_amount_a,
        min_amount_b,
    )
    .await;
}
