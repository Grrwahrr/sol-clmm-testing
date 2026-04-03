use solana_program_test::ProgramTestContext;
use solana_sdk::program_pack::Pack;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Keypair;
use solana_sdk::signer::Signer;
use solana_sdk::system_instruction;
use solana_sdk::transaction::Transaction;
use spl_associated_token_account::{
    get_associated_token_address_with_program_id, instruction::create_associated_token_account,
};

/// Configuration for a token mint.
///
/// This struct holds metadata about a token mint,
/// including its public key, the number of decimals,
/// and whether it uses the SPL Token 2022 program.
pub struct TokenConf {
    /// The public key of the mint account.
    pub key: Pubkey,
    /// The number of decimals for this token.
    pub decimals: u8,
    /// Whether this mint was created using the SPL Token 2022 program.
    pub is_2022: bool,
    /// Corresponding token program
    pub program: Pubkey,
}

/// Creates a token mint using the original SPL Token program.
///
/// # Arguments
/// * `ctx` - Mutable reference to the test context.
/// * `decimals` - Number of decimals for the token.
///
/// # Returns
/// A `TokenConf` instance containing metadata about the created mint.
pub async fn create_token_keg_mint(ctx: &mut ProgramTestContext, decimals: u8) -> TokenConf {
    let account = Keypair::new();
    let account_size = spl_token::state::Mint::LEN;
    let rent = ctx.banks_client.get_rent().await.unwrap();

    // Create and initialize the mint account.
    let instructions = vec![
        system_instruction::create_account(
            &ctx.payer.pubkey(),
            &account.pubkey(),
            rent.minimum_balance(account_size),
            account_size as u64,
            &spl_token::ID,
        ),
        spl_token::instruction::initialize_mint(
            &spl_token::ID,
            &account.pubkey(),
            &ctx.payer.pubkey(), // mint authority
            None,                // freeze authority
            decimals,
        )
        .unwrap(),
    ];

    // Submit the transaction to the test environment.
    let tx = Transaction::new_signed_with_payer(
        &instructions,
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer, &account],
        ctx.last_blockhash,
    );
    ctx.banks_client.process_transaction(tx).await.unwrap();

    // Validate the mint account was created and initialized.
    let account_data = ctx.banks_client.get_account(account.pubkey()).await.unwrap();
    assert!(account_data.is_some());

    let account_data = account_data.unwrap();
    let mint = spl_token::state::Mint::unpack(&account_data.data).unwrap();

    assert!(mint.is_initialized);
    assert_eq!(mint.decimals, decimals);

    TokenConf {
        key: account.pubkey(),
        decimals,
        is_2022: false,
        program: spl_token::id(),
    }
}

/// Creates a token mint using the SPL Token 2022 program.
///
/// # Arguments
/// * `ctx` - Mutable reference to the test context.
/// * `decimals` - Number of decimals for the token.
///
/// # Returns
/// A `TokenConf` instance containing metadata about the created mint.
pub async fn create_token_zqd_mint(ctx: &mut ProgramTestContext, decimals: u8) -> TokenConf {
    let account = Keypair::new();
    let account_size = spl_token_2022::state::Mint::LEN;
    let rent = ctx.banks_client.get_rent().await.unwrap();

    // Create and initialize the mint account with the Token-2022 program.
    let instructions = vec![
        system_instruction::create_account(
            &ctx.payer.pubkey(),
            &account.pubkey(),
            rent.minimum_balance(account_size),
            account_size as u64,
            &spl_token_2022::ID,
        ),
        spl_token_2022::instruction::initialize_mint(
            &spl_token_2022::ID,
            &account.pubkey(),
            &ctx.payer.pubkey(), // mint authority
            None,                // freeze authority
            decimals,
        )
        .unwrap(),
    ];

    let tx = Transaction::new_signed_with_payer(
        &instructions,
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer, &account],
        ctx.last_blockhash,
    );
    ctx.banks_client.process_transaction(tx).await.unwrap();

    // Validate the mint account was created and initialized.
    let account_data = ctx.banks_client.get_account(account.pubkey()).await.unwrap();
    assert!(account_data.is_some());

    let account_data = account_data.unwrap();
    let mint = spl_token_2022::state::Mint::unpack(&account_data.data).unwrap();

    assert!(mint.is_initialized);
    assert_eq!(mint.decimals, decimals);

    TokenConf {
        key: account.pubkey(),
        decimals,
        is_2022: true,
        program: spl_token_2022::id(),
    }
}

/// Mints tokens to an associated token account (ATA).
///
/// Automatically creates the ATA if it does not exist.
///
/// # Arguments
/// * `ctx` - Mutable reference to the test context.
/// * `token_info` - Metadata about the token mint.
/// * `to_wallet` - Wallet address to receive the tokens.
/// * `amount` - Token amount to mint (in base units, not adjusted for decimals).
pub async fn mint_to_ata(
    ctx: &mut ProgramTestContext,
    token_info: &TokenConf,
    to_wallet: &Pubkey,
    amount: u64,
) -> Pubkey {
    // Adjust the amount based on token decimals.
    let amount = amount * 10u64.pow(token_info.decimals as u32);

    // Determine the correct token program ID.
    let token_program_id = match token_info.is_2022 {
        true => &spl_token_2022::ID,
        false => &spl_token::ID,
    };

    // Derive the associated token address (ATA).
    let ata = get_associated_token_address_with_program_id(to_wallet, &token_info.key, token_program_id);

    let mut instructions = vec![];

    // Check if the ATA already exists; create it if not.
    let account = ctx.banks_client.get_account(ata).await.unwrap();
    if account.is_none() {
        instructions.push(create_associated_token_account(
            &ctx.payer.pubkey(), // payer
            to_wallet,           // owner
            &token_info.key,     // mint
            token_program_id,    // token program
        ));
    }

    // Add the mint_to instruction to the instruction list.
    instructions.push(
        spl_token_2022::instruction::mint_to(
            token_program_id,
            &token_info.key,
            &ata,
            &ctx.payer.pubkey(), // mint authority
            &[],                 // no multisig
            amount,
        )
        .unwrap(),
    );

    // Create and send the transaction.
    let tx = Transaction::new_signed_with_payer(
        &instructions,
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer],
        ctx.last_blockhash,
    );

    ctx.banks_client.process_transaction(tx).await.unwrap();

    ata
}

pub async fn get_token_balance(ctx: &mut ProgramTestContext, token_account: &Pubkey) -> u64 {
    let account_data = ctx
        .banks_client
        .get_account(*token_account)
        .await
        .expect("Failed to get token account")
        .expect("Token account not found");

    // Try unpacking as a standard SPL token account
    if let Ok(token_account) = spl_token::state::Account::unpack(&account_data.data) {
        return token_account.amount;
    }

    // Try unpacking as a Token-2022 token account
    if let Ok(token_account) = spl_token_2022::state::Account::unpack(&account_data.data) {
        return token_account.amount;
    }

    panic!("Account is not a valid SPL Token or Token-2022 account");
}
