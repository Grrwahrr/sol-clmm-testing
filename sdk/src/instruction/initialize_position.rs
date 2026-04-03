use clmm_interface::instruction::CLMMInstruction;
use clmm_interface::program::check_id;
use solana_program::instruction::{AccountMeta, Instruction};
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

pub fn initialize_position_ix(
    program_id: &Pubkey,
    payer: &Pubkey,
    pool: &Pubkey,
    position: &Pubkey,
    mint_token_a: &Pubkey,
    mint_token_b: &Pubkey,
    user_token_a: &Pubkey,
    user_token_b: &Pubkey,
    vault_token_a: &Pubkey,
    vault_token_b: &Pubkey,
    token_program_a: &Pubkey,
    token_program_b: &Pubkey,
    amount_a_max: u64,
    amount_b_max: u64,
    bin_id_lower: i32,
    slippage_bps: u16,
    distribution: Vec<u16>,
    bin_spans: Vec<&Pubkey>,
) -> Result<Instruction, ProgramError> {
    if !check_id(&program_id.to_bytes()) {
        return Err(ProgramError::IncorrectProgramId);
    }

    // Pack instruction data
    let data = pack(CLMMInstruction::InitializePosition {
        amount_a_max,
        amount_b_max,
        bin_id_lower,
        bin_num: distribution.len() as i32,
        slippage_bps,
        distribution,
    });

    // Create the account list
    let mut accounts = vec![
        AccountMeta::new(*payer, true),
        AccountMeta::new(*pool, false),
        AccountMeta::new(*position, false),
        AccountMeta::new_readonly(*mint_token_a, false),
        AccountMeta::new_readonly(*mint_token_b, false),
        AccountMeta::new(*user_token_a, false),
        AccountMeta::new(*user_token_b, false),
        AccountMeta::new(*vault_token_a, false),
        AccountMeta::new(*vault_token_b, false),
        AccountMeta::new_readonly(*token_program_a, false),
        AccountMeta::new_readonly(*token_program_b, false),
        AccountMeta::new_readonly(solana_program::system_program::id(), false),
        AccountMeta::new_readonly(solana_program::sysvar::rent::id(), false),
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
    if let CLMMInstruction::InitializePosition {
        amount_a_max,
        amount_b_max,
        bin_id_lower,
        bin_num,
        slippage_bps,
        distribution,
    } = &ix
    {
        let mut buf = Vec::with_capacity(27 + (*bin_num as usize * 2));

        buf.push(ix.ix_id()); // 1 byte - instruction id
        buf.extend_from_slice(&amount_a_max.to_le_bytes()); // 8 byte
        buf.extend_from_slice(&amount_b_max.to_le_bytes()); // 8 byte
        buf.extend_from_slice(&bin_id_lower.to_le_bytes()); // 4 byte
        buf.extend_from_slice(&bin_num.to_le_bytes()); // 4 byte
        buf.extend_from_slice(&slippage_bps.to_le_bytes()); // 2 byte
        for itm in distribution {
            buf.extend_from_slice(&itm.to_le_bytes()); // 2 byte * bin_num
        }

        return buf;
    }

    vec![]
}
