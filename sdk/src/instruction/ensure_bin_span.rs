use clmm_interface::instruction::CLMMInstruction;
use clmm_interface::program::check_id;
use solana_program::instruction::{AccountMeta, Instruction};
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

pub fn ensure_bin_span_ix(
    program_id: &Pubkey,
    payer: &Pubkey,
    pool: &Pubkey,
    bin_span: &Pubkey,
    start_bin: i32,
) -> Result<Instruction, ProgramError> {
    if !check_id(&program_id.to_bytes()) {
        return Err(ProgramError::IncorrectProgramId);
    }

    // Pack instruction data
    let data = pack(CLMMInstruction::EnsureBinSpan { start_bin });

    // Create the account list
    let accounts = vec![
        AccountMeta::new(*payer, true),
        AccountMeta::new_readonly(*pool, false),
        AccountMeta::new(*bin_span, false),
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
    if let CLMMInstruction::EnsureBinSpan { start_bin } = ix {
        let mut buf = Vec::with_capacity(5);

        buf.push(ix.ix_id()); // 1 byte - instruction id
        buf.extend_from_slice(&start_bin.to_le_bytes()); // 4 byte

        return buf;
    }

    vec![]
}
