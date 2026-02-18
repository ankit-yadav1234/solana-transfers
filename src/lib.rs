// lib.rs — Main Substreams module
// This is the entry point. The #[substreams::handlers::map] macro
// registers `map_transfers` as a Substreams map module.

mod pb; // brings in src/pb/mod.rs

use pb::solana::transfer::v1::{Transfer, Transfers};
use substreams::errors::Error;
use substreams_solana::pb::sf::solana::r#type::v1::Block;


/// map_transfers is called once per Solana block.
/// It receives the full block and returns all SOL transfers found in it.
#[substreams::handlers::map]
fn map_transfers(block: Block) -> Result<Transfers, Error> {
    let mut transfers: Vec<Transfer> = Vec::new();

    // Loop through every confirmed transaction in the block
    for confirmed_trx in &block.transactions {
        // Skip failed transactions — we only want successful ones
        let meta = match &confirmed_trx.meta {
            Some(m) => m,
            None => continue,
        };

        // Skip if transaction failed (err is Some means it failed)
        if meta.err.is_some() {
            continue;
        }

        let trx = match &confirmed_trx.transaction {
            Some(t) => t,
            None => continue,
        };

        let message = match &trx.message {
            Some(m) => m,
            None => continue,
        };

        // Account keys are the wallet addresses involved in this transaction
        let accounts = &message.account_keys;

        // ── TOP-LEVEL INSTRUCTIONS ──────────────────────────────────────
        for inst in &message.instructions {
            if let Some(transfer) = parse_system_transfer(inst.program_id_index as usize,
                                                           &inst.accounts,
                                                           &inst.data,
                                                           accounts) {
                transfers.push(transfer);
            }
        }

        // ── INNER INSTRUCTIONS (instructions called by other programs) ──
        for inner_set in &meta.inner_instructions {
            for inner_inst in &inner_set.instructions {
                if let Some(transfer) = parse_system_transfer(inner_inst.program_id_index as usize,
                                                               &inner_inst.accounts,
                                                               &inner_inst.data,
                                                               accounts) {
                    transfers.push(transfer);
                }
            }
        }
    }

    Ok(Transfers { transfers })
}

/// Checks if an instruction is a System Program Transfer (instruction type 2).
/// Returns a Transfer struct if it is, or None if it isn't.
fn parse_system_transfer(
    program_id_index: usize,
    inst_accounts: &[u8],
    data: &[u8],
    accounts: &[Vec<u8>],
) -> Option<Transfer> {
    // Safety check: make sure the program_id_index is valid
    if program_id_index >= accounts.len() {
        return None;
    }

    // Check if this instruction belongs to the System Program
    // System Program ID is 32 bytes of zeros (Base58: "111111...")
    // This is much faster than bs58 decoding every time
    let program_id_bytes = &accounts[program_id_index];
    if program_id_bytes != &[0u8; 32] {
        return None;
    }

    // System Program instruction layout:
    //   bytes 0-3  → instruction type (u32, little-endian)
    //               type 2 = Transfer
    //   bytes 4-11 → amount in lamports (u64, little-endian)
    if data.len() < 12 {
        return None;
    }

    let instruction_type = u32::from_le_bytes(data[0..4].try_into().ok()?);
    if instruction_type != 2 {
        return None; // Not a transfer instruction
    }

    // Transfer instruction accounts: [source, destination]
    if inst_accounts.len() < 2 {
        return None;
    }

    let from_idx = inst_accounts[0] as usize;
    let to_idx   = inst_accounts[1] as usize;

    if from_idx >= accounts.len() || to_idx >= accounts.len() {
        return None;
    }

    let amount = u64::from_le_bytes(data[4..12].try_into().ok()?);

    Some(Transfer {
        from:   bs58::encode(&accounts[from_idx]).into_string(),
        to:     bs58::encode(&accounts[to_idx]).into_string(),
        amount,
    })
}
