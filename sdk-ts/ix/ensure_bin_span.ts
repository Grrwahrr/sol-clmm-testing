import { CLMMInstruction, PROGRAM_ID } from "../constants";
import {
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
  TransactionInstruction,
} from "@solana/web3.js";

export function ensureBinSpan(
  payer: PublicKey,
  pool: PublicKey,
  binSpan: PublicKey,
  startBin: number,
) {
  return new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: pool, isSigner: false, isWritable: false },
      { pubkey: binSpan, isSigner: false, isWritable: true },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
      { pubkey: SYSVAR_RENT_PUBKEY, isSigner: false, isWritable: false },
    ],
    data: encodeEnsureBinSpanData(startBin),
  });
}

function encodeEnsureBinSpanData(startBin: number): Buffer {
  const buffer = Buffer.alloc(1 + 4); // 1 byte instruction + 4 bytes start_bin
  let offset = 0;
  buffer.writeUInt8(CLMMInstruction.EnsureBinSpan, offset++);
  buffer.writeInt32LE(startBin, offset); // Using signed integer as original is i32
  return buffer;
}
