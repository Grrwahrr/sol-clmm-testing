use clmm_interface::instruction::CLMMInstruction;
use clmm_interface::program::check_id;
use solana_program::instruction::{AccountMeta, Instruction};
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

pub fn swap_ix(
    program_id: &Pubkey,
    payer: &Pubkey,
    pool: &Pubkey,
    mint_in: &Pubkey,
    mint_out: &Pubkey,
    vault_token_in: &Pubkey,
    vault_token_out: &Pubkey,
    user_token_in: &Pubkey,
    user_token_out: &Pubkey,
    token_program_in: &Pubkey,
    token_program_out: &Pubkey,
    bin_spans: Vec<&Pubkey>,
    amount_in: u64,
    amount_out_min: u64,
) -> Result<Instruction, ProgramError> {
    if !check_id(&program_id.to_bytes()) {
        return Err(ProgramError::IncorrectProgramId);
    }

    // Pack instruction data
    let data = pack(CLMMInstruction::Swap {
        amount_in,
        amount_out_min,
    });

    // Create the account list
    let mut accounts = vec![
        AccountMeta::new(*payer, true),
        AccountMeta::new(*pool, false),
        AccountMeta::new_readonly(*mint_in, false),
        AccountMeta::new_readonly(*mint_out, false),
        AccountMeta::new(*vault_token_in, false),
        AccountMeta::new(*vault_token_out, false),
        AccountMeta::new(*user_token_in, false),
        AccountMeta::new(*user_token_out, false),
        AccountMeta::new_readonly(*token_program_in, false),
        AccountMeta::new_readonly(*token_program_out, false),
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
    if let CLMMInstruction::Swap {
        amount_in,
        amount_out_min,
    } = ix
    {
        let mut buf = Vec::with_capacity(17);

        buf.push(ix.ix_id()); // 1 byte - instruction id
        buf.extend_from_slice(&amount_in.to_le_bytes()); // 8 byte
        buf.extend_from_slice(&amount_out_min.to_le_bytes()); // 8 byte

        return buf;
    }

    vec![]
}
