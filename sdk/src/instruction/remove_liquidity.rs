use clmm_interface::instruction::CLMMInstruction;
use clmm_interface::program::check_id;
use solana_program::instruction::{AccountMeta, Instruction};
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

pub fn remove_liquidity_ix(
    program_id: &Pubkey,
    payer: &Pubkey,
    pool: &Pubkey,
    position: &Pubkey,
    mint_a: &Pubkey,
    mint_b: &Pubkey,
    vault_a: &Pubkey,
    vault_b: &Pubkey,
    user_a: &Pubkey,
    user_b: &Pubkey,
    token_program_a: &Pubkey,
    token_program_b: &Pubkey,
    bin_spans: Vec<&Pubkey>,
    liquidity: u128,
    amount_a_min: u64,
    amount_b_min: u64,
) -> Result<Instruction, ProgramError> {
    if !check_id(&program_id.to_bytes()) {
        return Err(ProgramError::IncorrectProgramId);
    }

    // Pack instruction data
    let data = pack(CLMMInstruction::RemoveLiquidity {
        liquidity,
        amount_a_min,
        amount_b_min,
    });

    // Create the account list
    let mut accounts = vec![
        AccountMeta::new(*payer, true),
        AccountMeta::new_readonly(*pool, false),
        AccountMeta::new(*position, false),
        AccountMeta::new_readonly(*mint_a, false),
        AccountMeta::new_readonly(*mint_b, false),
        AccountMeta::new(*vault_a, false),
        AccountMeta::new(*vault_b, false),
        AccountMeta::new(*user_a, false),
        AccountMeta::new(*user_b, false),
        AccountMeta::new_readonly(*token_program_a, false),
        AccountMeta::new_readonly(*token_program_b, false),
    ];
    for bin in bin_spans {
        accounts.push(AccountMeta::new(*bin, false));
    }

    // Build Solana IX struct
    Ok(Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn pack(ix: CLMMInstruction) -> Vec<u8> {
    if let CLMMInstruction::RemoveLiquidity {
        liquidity,
        amount_a_min,
        amount_b_min,
    } = ix
    {
        let mut buf = Vec::with_capacity(33);

        buf.push(ix.ix_id()); // 1 byte - instruction id
        buf.extend_from_slice(&liquidity.to_le_bytes()); // 16 byte
        buf.extend_from_slice(&amount_a_min.to_le_bytes()); // 8 byte
        buf.extend_from_slice(&amount_b_min.to_le_bytes()); // 8 byte

        return buf;
    }

    vec![]
}
