import {
  BIN_SEED,
  BINS_PER_SPAN,
  CLMMInstruction,
  POOL_SEED,
  POOL_VAULT_SEED,
  PROGRAM_ID,
} from "../constants";
import { toLeBytes } from "../helpers";
import {
  Connection,
  PublicKey,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";
import {
  getAssociatedTokenAddressSync,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

export function swap(
  payer: PublicKey,
  pool: PublicKey,
  mintIn: PublicKey,
  mintOut: PublicKey,
  vaultTokenIn: PublicKey,
  vaultTokenOut: PublicKey,
  userTokenIn: PublicKey,
  userTokenOut: PublicKey,
  tokenProgramIn: PublicKey,
  tokenProgramOut: PublicKey,
  binSpans: PublicKey[],
  amountIn: bigint,
  amountOutMin: bigint,
) {
  return new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: pool, isSigner: false, isWritable: true },
      { pubkey: mintIn, isSigner: false, isWritable: false },
      { pubkey: mintOut, isSigner: false, isWritable: false },
      { pubkey: vaultTokenIn, isSigner: false, isWritable: true },
      { pubkey: vaultTokenOut, isSigner: false, isWritable: true },
      { pubkey: userTokenIn, isSigner: false, isWritable: true },
      { pubkey: userTokenOut, isSigner: false, isWritable: true },
      { pubkey: tokenProgramIn, isSigner: false, isWritable: false },
      { pubkey: tokenProgramOut, isSigner: false, isWritable: false },
      ...binSpans.map((binSpan) => ({
        pubkey: binSpan,
        isSigner: false,
        isWritable: true,
      })),
    ],
    data: encodeSwapData(amountIn, amountOutMin),
  });
}

export async function swapOnDefaultPool(
  connection: Connection,
  payerPubkey: PublicKey,
  mintIn: PublicKey,
  mintOut: PublicKey,
  amountIn: bigint,
  amountOutMin: bigint,
): Promise<Transaction> {
  // Sort mints
  const [tokenA, tokenB] = [mintIn, mintOut].sort((a, b) =>
    a.toBuffer().compare(b.toBuffer()),
  );

  // Derive pool
  const [pool] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_SEED), tokenA.toBuffer(), tokenB.toBuffer()],
    PROGRAM_ID,
  );

  // Derive vaults
  const [vaultIn] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_VAULT_SEED), mintIn.toBuffer()],
    PROGRAM_ID,
  );
  const [vaultOut] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_VAULT_SEED), mintOut.toBuffer()],
    PROGRAM_ID,
  );

  // Get payer token accounts
  const userTokenIn = getAssociatedTokenAddressSync(mintIn, payerPubkey);

  const userTokenOut = getAssociatedTokenAddressSync(mintOut, payerPubkey);

  // Calculate active bin ID from price
  const activeBinId = await getActiveBinId(connection, pool);

  // Determine swap direction based on token order
  const swapDirection = mintIn.equals(tokenA) ? "aToB" : "bToA";

  // Calculate bin span indices
  const spanSize = BINS_PER_SPAN;
  const currentSpanIndex = Math.floor(activeBinId / spanSize) * spanSize;
  const adjacentSpanIndex =
    swapDirection === "aToB"
      ? currentSpanIndex + spanSize
      : currentSpanIndex - spanSize;

  // Derive bin span PDAs
  const [binSpan0] = PublicKey.findProgramAddressSync(
    [Buffer.from(BIN_SEED), pool.toBuffer(), toLeBytes(currentSpanIndex)],
    PROGRAM_ID,
  );
  const [binSpan1] = PublicKey.findProgramAddressSync(
    [Buffer.from(BIN_SEED), pool.toBuffer(), toLeBytes(adjacentSpanIndex)],
    PROGRAM_ID,
  );

  const instruction = swap(
    payerPubkey,
    pool,
    mintIn,
    mintOut,
    vaultIn,
    vaultOut,
    userTokenIn,
    userTokenOut,
    TOKEN_PROGRAM_ID,
    TOKEN_PROGRAM_ID,
    [binSpan0, binSpan1],
    amountIn,
    amountOutMin,
  );

  return new Transaction().add(instruction);
}

function encodeSwapData(amountIn: bigint, amountOutMin: bigint): Buffer {
  const buffer = Buffer.alloc(1 + 8 + 8); // u8 + u64 + u64
  let offset = 0;
  buffer.writeUInt8(CLMMInstruction.Swap, offset++); // Discriminant
  buffer.writeBigUInt64LE(amountIn, offset);
  offset += 8;
  buffer.writeBigUInt64LE(amountOutMin, offset);
  return buffer;
}

async function getActiveBinId(
  connection: Connection,
  poolAddress: PublicKey,
): Promise<number> {
  const accountInfo = await connection.getAccountInfo(poolAddress);
  if (!accountInfo?.data) {
    throw new Error("Pool account not found");
  }

  // Check length
  const ACTIVE_BIN_OFFSET = 156;
  if (accountInfo.data.length < ACTIVE_BIN_OFFSET + 4) {
    throw new Error("Invalid pool account data length");
  }

  // Check account discriminator (first 8 bytes)
  const DISCRIMINATOR = Buffer.from([2, 0, 0, 0, 0, 0, 0, 0]);
  if (!accountInfo.data.slice(0, 8).equals(DISCRIMINATOR)) {
    throw new Error("Invalid pool account");
  }

  return accountInfo.data.readInt32LE(ACTIVE_BIN_OFFSET);
} //TODO remove me. this should be handled by API giving pool info with active bin instead
