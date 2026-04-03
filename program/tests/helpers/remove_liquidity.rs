use crate::helpers::token::{get_token_balance, TokenConf};
use crate::helpers::MY_PROGRAM_ID;
use clmm_interface::state::bin_span::BIN_SEED;
use clmm_interface::utils::{bin_span_index, BINS_PER_SPAN};
use solana_program_test::ProgramTestContext;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::transaction::Transaction;

pub async fn execute_remove_liquidity(
    ctx: &mut ProgramTestContext,
    user: &Keypair,
    pool: &Pubkey,
    position: &Pubkey,
    token_a: &TokenConf,
    token_b: &TokenConf,
    vault_a: &Pubkey,
    vault_b: &Pubkey,
    user_token_a: &Pubkey,
    user_token_b: &Pubkey,
    liquidity: u128,
    min_amount_a: u64,
    min_amount_b: u64,
) {
    // Get user balances before removing liquidity
    let user_a_before = get_token_balance(ctx, user_token_a).await;
    let user_b_before = get_token_balance(ctx, user_token_b).await;
    let vault_a_before = get_token_balance(ctx, vault_a).await;
    let vault_b_before = get_token_balance(ctx, vault_b).await;

    // Get position data to determine bin spans
    let position_data = crate::helpers::position::get_position_data(ctx, position).await;

    // Derive the PDA for the bin span account based on the seed, pool and offset.
    let bin_span_index_0 = bin_span_index(position_data.bin_id_lower);
    let bin_span_index_1 = bin_span_index_0 + BINS_PER_SPAN as i32;
    let (bin_span_0, _bump_bin) = Pubkey::find_program_address(
        &[BIN_SEED, &pool.to_bytes(), &bin_span_index_0.to_le_bytes()],
        &MY_PROGRAM_ID,
    );
    let (bin_span_1, _bump_bin) = Pubkey::find_program_address(
        &[BIN_SEED, &pool.to_bytes(), &bin_span_index_1.to_le_bytes()],
        &MY_PROGRAM_ID,
    );

    // Build instruction
    let instructions = vec![clmm_sdk::instruction::remove_liquidity_ix(
        &MY_PROGRAM_ID,
        &user.pubkey(),
        pool,
        position,
        &token_a.key,
        &token_b.key,
        vault_a,
        vault_b,
        user_token_a,
        user_token_b,
        &token_a.program,
        &token_b.program,
        vec![&bin_span_0, &bin_span_1],
        liquidity,
        min_amount_a,
        min_amount_b,
    )
    .unwrap()];

    // Execute transaction
    let tx =
        Transaction::new_signed_with_payer(&instructions, Some(&user.pubkey()), &[user], ctx.last_blockhash);

    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("Remove liquidity failed");

    // Verify balances
    let user_a_after = get_token_balance(ctx, user_token_a).await;
    let user_b_after = get_token_balance(ctx, user_token_b).await;
    let vault_a_after = get_token_balance(ctx, vault_a).await;
    let vault_b_after = get_token_balance(ctx, vault_b).await;

    // User tokens should increase
    assert!(user_a_before < user_a_after);
    assert!(user_b_before < user_b_after);

    // Vault tokens should decrease
    assert!(vault_a_after < vault_a_before);
    assert!(vault_b_after < vault_b_before);

    // Verify the amounts match
    let a_delta = user_a_after - user_a_before;
    let b_delta = user_b_after - user_b_before;
    assert_eq!(vault_a_before - vault_a_after, a_delta);
    assert_eq!(vault_b_before - vault_b_after, b_delta);
}
