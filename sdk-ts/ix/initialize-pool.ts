import {
  BIN_SEED,
  CLMMInstruction,
  CONFIG_SEED,
  POOL_SEED,
  POOL_VAULT_SEED,
  PROGRAM_ID,
} from "../constants";
import { binSpanIndex, calculateBinIdFromPrice, toLeBytes } from "../helpers";
import {
  Connection,
  Keypair,
  PublicKey,
  sendAndConfirmTransaction,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token";

export function initializePool(
  payer: PublicKey,
  config: PublicKey,
  pool: PublicKey,
  binSpan: PublicKey,
  tokenMintA: PublicKey,
  tokenMintB: PublicKey,
  tokenVaultA: PublicKey,
  tokenVaultB: PublicKey,
  tokenProgramA: PublicKey,
  tokenProgramB: PublicKey,
  binStep: number,
  initialPrice: number,
) {
  return new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: config, isSigner: false, isWritable: false },
      { pubkey: pool, isSigner: false, isWritable: true },
      { pubkey: binSpan, isSigner: false, isWritable: true },
      { pubkey: tokenMintA, isSigner: false, isWritable: false },
      { pubkey: tokenMintB, isSigner: false, isWritable: false },
      { pubkey: tokenVaultA, isSigner: false, isWritable: true },
      { pubkey: tokenVaultB, isSigner: false, isWritable: true },
      { pubkey: tokenProgramA, isSigner: false, isWritable: false },
      { pubkey: tokenProgramB, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
      { pubkey: SYSVAR_RENT_PUBKEY, isSigner: false, isWritable: false },
    ],
    data: encodeInitializePoolData(binStep, initialPrice),
  });
}

export async function initializePoolDefault(
  connection: Connection,
  payer: Keypair,
  tokenMintA: PublicKey,
  tokenMintB: PublicKey,
  binStep: number,
  initialPrice: number,
) {
  // Find the config account
  const [config] = PublicKey.findProgramAddressSync(
    [Buffer.from(CONFIG_SEED)],
    PROGRAM_ID,
  );

  const [tokenA, tokenB] = [tokenMintA, tokenMintB].sort((a, b) =>
    a.toBuffer().compare(b.toBuffer()),
  );

  // Derive pool
  const [pool] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_SEED), tokenA.toBuffer(), tokenB.toBuffer()], // Use Buffer for seed
    PROGRAM_ID,
  );

  // Derive vaults
  const [vaultA] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_VAULT_SEED), tokenA.toBuffer()], // Use Buffer instead of Uint8Array
    PROGRAM_ID,
  );
  const [vaultB] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_VAULT_SEED), tokenB.toBuffer()],
    PROGRAM_ID,
  );

  // Calculate initial bin ID from price
  const binId = calculateBinIdFromPrice(initialPrice, binStep);

  // Calculate bin span index
  const binSpanStart = binSpanIndex(binId);

  // Derive bin span account
  const [binSpan] = PublicKey.findProgramAddressSync(
    [Buffer.from(BIN_SEED), pool.toBuffer(), toLeBytes(binSpanStart)],
    PROGRAM_ID,
  );

  const instruction = initializePool(
    payer.publicKey,
    config,
    pool,
    binSpan,
    tokenA,
    tokenB,
    vaultA,
    vaultB,
    TOKEN_PROGRAM_ID,
    TOKEN_PROGRAM_ID,
    binStep,
    initialPrice,
  );

  const tx = new Transaction().add(instruction);
  await sendAndConfirmTransaction(connection, tx, [payer]);

  return pool;
}

function encodeInitializePoolData(
  binStep: number,
  initialPrice: number,
): Buffer {
  const buffer = Buffer.alloc(1 + 2 + 8); // 1 byte instruction + 2 bytes bin_step + 8 bytes initial_price
  let offset = 0;
  buffer.writeUInt8(CLMMInstruction.InitializePool, offset++);
  buffer.writeUInt16LE(binStep, offset);
  offset += 2;
  buffer.writeDoubleLE(initialPrice, offset);
  return buffer;
}
