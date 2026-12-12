use solana_account_info::AccountInfo;
use solana_cpi::invoke;
use solana_program_entrypoint::{entrypoint, ProgramResult};
use solana_program_error::ProgramError;
use solana_pubkey::Pubkey;
use spl_memo_interface::{instruction::build_memo, v3};

entrypoint!(hello);

fn hello(_: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    if data != b"Hello Solana" {
        return Err(ProgramError::InvalidInstructionData);
    }
    let [memo] = accounts else {
        return Err(ProgramError::InvalidArgument);
    };
    if memo.key != &v3::ID {
        return Err(ProgramError::IncorrectProgramId);
    }
    invoke(&build_memo(&v3::ID, data, &[]), accounts)
}
