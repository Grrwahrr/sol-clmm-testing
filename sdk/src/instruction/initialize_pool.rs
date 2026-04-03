use clmm_interface::instruction::CLMMInstruction;
use clmm_interface::program::check_id;
use solana_program::instruction::{AccountMeta, Instruction};
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

pub fn initialize_pool_ix(
    program_id: &Pubkey,
    payer: &Pubkey,
    config: &Pubkey,
    pool: &Pubkey,
    bin_span: &Pubkey,
    token_mint_a: &Pubkey,
    token_mint_b: &Pubkey,
    token_vault_a: &Pubkey,
    token_vault_b: &Pubkey,
    token_program_a: &Pubkey,
    token_program_b: &Pubkey,
    bin_step: u16,
    initial_price: f64,
) -> Result<Instruction, ProgramError> {
    if !check_id(&program_id.to_bytes()) {
        return Err(ProgramError::IncorrectProgramId);
    }

    // Pack instruction data
    let data = pack(CLMMInstruction::InitializePool {
        bin_step,
        initial_price,
    });

    // Create the account list
    let accounts = vec![
        AccountMeta::new(*payer, true),
        AccountMeta::new_readonly(*config, false),
        AccountMeta::new(*pool, false),
        AccountMeta::new(*bin_span, false),
        AccountMeta::new_readonly(*token_mint_a, false),
        AccountMeta::new_readonly(*token_mint_b, false),
        AccountMeta::new(*token_vault_a, false),
        AccountMeta::new(*token_vault_b, false),
        AccountMeta::new_readonly(*token_program_a, false),
        AccountMeta::new_readonly(*token_program_b, false),
        AccountMeta::new_readonly(solana_program::system_program::id(), false),
        AccountMeta::new_readonly(solana_program::sysvar::rent::id(), false),
    ];

    // Build Solana IX struct
    Ok(Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn pack(ix: CLMMInstruction) -> Vec<u8> {
    if let CLMMInstruction::InitializePool {
        ref bin_step,
        ref initial_price,
    } = ix
    {
        let mut buf = Vec::with_capacity(11);

        buf.push(ix.ix_id()); // 1 byte - instruction id
        buf.extend_from_slice(&bin_step.to_le_bytes()); // 2 byte
        buf.extend_from_slice(&initial_price.to_le_bytes()); // 8 byte

        return buf;
    }

    vec![]
}
