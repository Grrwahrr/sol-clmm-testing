use solana_program_test::ProgramTestContext;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signer;
use solana_sdk::system_instruction;
use solana_sdk::transaction::Transaction;

pub mod add_liquidity;
pub mod config;
pub mod pool;
pub mod position;
pub mod remove_liquidity;
pub mod swap;
pub mod token;

pub const MY_PROGRAM_ID: Pubkey = Pubkey::new_from_array(clmm_interface::program::ID);

pub async fn fund_user(ctx: &mut ProgramTestContext, user: &Pubkey, lamports: u64) {
    let tx = Transaction::new_signed_with_payer(
        &[system_instruction::transfer(&ctx.payer.pubkey(), user, lamports)],
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer],
        ctx.last_blockhash,
    );
    ctx.banks_client.process_transaction(tx).await.unwrap();
}
