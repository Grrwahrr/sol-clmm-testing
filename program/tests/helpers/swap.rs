use crate::helpers::token::{get_token_balance, TokenConf};
use crate::helpers::MY_PROGRAM_ID;
use clmm_interface::state::bin_span::BIN_SEED;
use clmm_interface::utils::{bin_span_index, BINS_PER_SPAN};
use solana_program_test::ProgramTestContext;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::transaction::Transaction;

pub async fn execute_swap(
    ctx: &mut ProgramTestContext,
    user: &Keypair,
    pool: &Pubkey,
    token_in: &TokenConf,
    token_out: &TokenConf,
    vault_token_in: &Pubkey,
    vault_token_out: &Pubkey,
    user_token_in: &Pubkey,
    user_token_out: &Pubkey,
    amount_in: u64,
    amount_out_min: u64,
) {
    // Get user balance before the swap
    let swap_in_before = get_token_balance(ctx, &user_token_in).await;
    let swap_out_before = get_token_balance(ctx, &user_token_out).await;

    // Get the active bin id from the pool
    let active_bin_id = crate::helpers::pool::get_active_bin_id(ctx, pool).await;

    // Swap direction
    let a_to_b = token_in.key.lt(&token_out.key);

    // Derive the PDA for the bin span accounts
    let bin_span_index_0 = bin_span_index(active_bin_id);
    let bin_span_index_1 = match a_to_b {
        true => bin_span_index_0 + BINS_PER_SPAN as i32,
        false => bin_span_index_0 - BINS_PER_SPAN as i32,
    };
    let (bin_span_0, _bump_bin) = Pubkey::find_program_address(
        &[BIN_SEED, &pool.to_bytes(), &bin_span_index_0.to_le_bytes()],
        &MY_PROGRAM_ID,
    );
    let (bin_span_1, _bump_bin) = Pubkey::find_program_address(
        &[BIN_SEED, &pool.to_bytes(), &bin_span_index_1.to_le_bytes()],
        &MY_PROGRAM_ID,
    );

    // Bin spans for the swap
    let bin_spans = vec![&bin_span_0, &bin_span_1];

    let instructions = vec![clmm_sdk::instruction::swap_ix(
        &MY_PROGRAM_ID,
        &user.pubkey(),
        &pool,
        &token_in.key,
        &token_out.key,
        &vault_token_in,
        &vault_token_out,
        &user_token_in,
        &user_token_out,
        &token_in.program,
        &token_out.program,
        bin_spans,
        amount_in,
        amount_out_min,
    )
    .unwrap()];

    let tx =
        Transaction::new_signed_with_payer(&instructions, Some(&user.pubkey()), &[&user], ctx.last_blockhash);

    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("Swap failed");

    // Verify balances
    let swap_in_after = get_token_balance(ctx, &user_token_in).await;
    let swap_out_after = get_token_balance(ctx, &user_token_out).await;

    assert!(swap_in_before > swap_in_after);
    assert!(swap_out_before < swap_out_after);
}
