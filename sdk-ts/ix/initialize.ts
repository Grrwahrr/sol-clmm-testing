import { CLMMInstruction, CONFIG_SEED, PROGRAM_ID } from "../constants";
import {
  Connection,
  Keypair,
  PublicKey,
  sendAndConfirmTransaction,
  SystemProgram,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";

export function initialize(
  payer: PublicKey,
  configAccount: PublicKey,
  adminAuthority: PublicKey,
  feeAuthority: PublicKey,
  poolCreationAuthority: PublicKey,
  defaultFee: number,
  defaultProtocolFee: number,
) {
  return new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: configAccount, isSigner: false, isWritable: true },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data: encodeInitializeData(
      adminAuthority,
      feeAuthority,
      poolCreationAuthority,
      defaultFee,
      defaultProtocolFee,
    ),
  });
}

export async function initializeDefault(
  connection: Connection,
  payer: Keypair,
  adminAuthority: PublicKey,
  feeAuthority: PublicKey,
  poolCreationAuthority: PublicKey,
  defaultFee: number,
  defaultProtocolFee: number,
) {
  // Find the config account
  const [config] = PublicKey.findProgramAddressSync(
    [Buffer.from(CONFIG_SEED)],
    PROGRAM_ID,
  );

  const instruction = initialize(
    payer.publicKey,
    config,
    adminAuthority,
    feeAuthority,
    poolCreationAuthority,
    defaultFee,
    defaultProtocolFee,
  );

  const tx = new Transaction().add(instruction);
  await sendAndConfirmTransaction(connection, tx, [payer]);
}

function encodeInitializeData(
  adminAuthority: PublicKey,
  feeAuthority: PublicKey,
  poolCreationAuthority: PublicKey,
  defaultFee: number,
  defaultProtocolFee: number,
): Buffer {
  const buffer = Buffer.alloc(1 + 32 * 3 + 4);
  let offset = 0;
  buffer.writeUInt8(CLMMInstruction.Initialize, offset++); // Discriminant
  buffer.set(adminAuthority.toBytes(), offset);
  offset += 32;
  buffer.set(feeAuthority.toBytes(), offset);
  offset += 32;
  buffer.set(poolCreationAuthority.toBytes(), offset);
  offset += 32;
  buffer.writeUInt16LE(defaultFee, offset);
  offset += 2;
  buffer.writeUInt16LE(defaultProtocolFee, offset);
  return buffer;
}
