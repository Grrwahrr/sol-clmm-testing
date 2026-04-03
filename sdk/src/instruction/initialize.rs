use clmm_interface::instruction::CLMMInstruction;
use clmm_interface::program::check_id;
use solana_program::instruction::{AccountMeta, Instruction};
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

pub fn initialize_ix(
    program_id: &Pubkey,
    payer: &Pubkey,
    config: &Pubkey,
    admin_authority: &Pubkey,
    pool_creation_authority: &Pubkey,
    fee_authority: &Pubkey,
    default_fee: u16,
    default_protocol_fee: u16,
) -> Result<Instruction, ProgramError> {
    if !check_id(&program_id.to_bytes()) {
        return Err(ProgramError::IncorrectProgramId);
    }

    // Pack instruction data
    let data = pack(CLMMInstruction::Initialize {
        admin_authority: admin_authority.to_bytes(),
        pool_creation_authority: pool_creation_authority.to_bytes(),
        fee_authority: fee_authority.to_bytes(),
        default_fee,
        default_protocol_fee,
    });

    // Create the account list
    let accounts = vec![
        AccountMeta::new(*payer, true),
        AccountMeta::new(*config, false),
        AccountMeta::new_readonly(solana_program::system_program::id(), false),
    ];

    // Build Solana IX struct
    Ok(Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn pack(ix: CLMMInstruction) -> Vec<u8> {
    if let CLMMInstruction::Initialize {
        admin_authority,
        pool_creation_authority,
        fee_authority,
        default_fee,
        default_protocol_fee,
    } = ix
    {
        let mut buf = Vec::with_capacity(105);

        buf.push(ix.ix_id()); // 1 byte - instruction id
        buf.extend_from_slice(admin_authority.as_ref()); // 32 byte
        buf.extend_from_slice(pool_creation_authority.as_ref()); // 32 byte
        buf.extend_from_slice(fee_authority.as_ref()); // 32 byte
        buf.extend_from_slice(&default_fee.to_le_bytes()); // 4 byte
        buf.extend_from_slice(&default_protocol_fee.to_le_bytes()); // 4 byte

        return buf;
    }

    vec![]
}
