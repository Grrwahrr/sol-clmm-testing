import {
  BIN_SEED,
  BINS_PER_SPAN,
  CLMMInstruction,
  POOL_SEED,
  POOL_VAULT_SEED,
  POSITION_SIZE,
  PROGRAM_ID,
} from "../constants";
import { ensureBinSpan } from "./ensure_bin_span";
import { binSpanIndex, toLeBytes } from "../helpers";
import {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";
import {
  getAssociatedTokenAddressSync,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

export function initializePosition(
  payer: PublicKey,
  poolAccount: PublicKey,
  positionAccount: PublicKey,
  mintTokenA: PublicKey,
  mintTokenB: PublicKey,
  userTokenA: PublicKey,
  userTokenB: PublicKey,
  vaultTokenA: PublicKey,
  vaultTokenB: PublicKey,
  tokenProgramA: PublicKey,
  tokenProgramB: PublicKey,
  amountAMax: bigint,
  amountBMax: bigint,
  binIdLower: number,
  slippageBps: number,
  distribution: number[],
  binSpans: PublicKey[],
) {
  return new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: poolAccount, isSigner: false, isWritable: true },
      { pubkey: positionAccount, isSigner: false, isWritable: true },
      { pubkey: mintTokenA, isSigner: false, isWritable: false },
      { pubkey: mintTokenB, isSigner: false, isWritable: false },
      { pubkey: userTokenA, isSigner: false, isWritable: true },
      { pubkey: userTokenB, isSigner: false, isWritable: true },
      { pubkey: vaultTokenA, isSigner: false, isWritable: true },
      { pubkey: vaultTokenB, isSigner: false, isWritable: true },
      { pubkey: tokenProgramA, isSigner: false, isWritable: false },
      { pubkey: tokenProgramB, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
      { pubkey: SYSVAR_RENT_PUBKEY, isSigner: false, isWritable: false },
      ...binSpans.map((binSpan) => ({
        pubkey: binSpan,
        isSigner: false,
        isWritable: true,
      })),
    ],
    data: encodeInitializePositionData(
      amountAMax,
      amountBMax,
      binIdLower,
      slippageBps,
      distribution,
    ),
  });
}

export async function initializePositionDefault(
  connection: Connection,
  payerPubkey: PublicKey,
  mintTokenA: PublicKey,
  mintTokenB: PublicKey,
  amountAMax: bigint,
  amountBMax: bigint,
  binIdLower: number,
  slippageBps: number,
  distribution: number[],
): Promise<[Transaction, Keypair]> {
  // Sort mints
  const [tokenA, tokenB] = [mintTokenA, mintTokenB].sort((a, b) =>
    a.toBuffer().compare(b.toBuffer()),
  );

  // Derive pool
  const [pool] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_SEED), tokenA.toBuffer(), tokenB.toBuffer()],
    PROGRAM_ID,
  );

  // Derive vaults
  const [vaultA] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_VAULT_SEED), tokenA.toBuffer()],
    PROGRAM_ID,
  );
  const [vaultB] = PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_VAULT_SEED), tokenB.toBuffer()],
    PROGRAM_ID,
  );

  // Get payer token accounts
  const userTokenA = getAssociatedTokenAddressSync(tokenA, payerPubkey);

  const userTokenB = getAssociatedTokenAddressSync(tokenB, payerPubkey);

  // Create position account
  const positionAccount = Keypair.generate();
  const rentExemption =
    await connection.getMinimumBalanceForRentExemption(POSITION_SIZE);
  const createAccountIx = SystemProgram.createAccount({
    fromPubkey: payerPubkey,
    newAccountPubkey: positionAccount.publicKey,
    lamports: rentExemption,
    space: POSITION_SIZE,
    programId: PROGRAM_ID,
  });

  // Calculate bin spans
  const binSpanIndex0 = binSpanIndex(binIdLower);
  const binSpanIndex1 = binSpanIndex0 + BINS_PER_SPAN;

  // Derive bin span PDAs
  const [binSpan0] = PublicKey.findProgramAddressSync(
    [Buffer.from(BIN_SEED), pool.toBuffer(), toLeBytes(binSpanIndex0)],
    PROGRAM_ID,
  );
  const [binSpan1] = PublicKey.findProgramAddressSync(
    [Buffer.from(BIN_SEED), pool.toBuffer(), toLeBytes(binSpanIndex1)],
    PROGRAM_ID,
  );

  // Create ensure bin span instructions
  const ensureBinSpan0Ix = ensureBinSpan(
    payerPubkey,
    pool,
    binSpan0,
    binSpanIndex0,
  );
  const ensureBinSpan1Ix = ensureBinSpan(
    payerPubkey,
    pool,
    binSpan1,
    binSpanIndex1,
  );

  const initializeIx = initializePosition(
    payerPubkey,
    pool,
    positionAccount.publicKey,
    tokenA,
    tokenB,
    userTokenA,
    userTokenB,
    vaultA,
    vaultB,
    TOKEN_PROGRAM_ID,
    TOKEN_PROGRAM_ID,
    amountAMax,
    amountBMax,
    binIdLower,
    slippageBps,
    distribution,
    [binSpan0, binSpan1],
  );

  // Build transaction and return together with the position key pair
  return [
    new Transaction()
      .add(createAccountIx)
      .add(ensureBinSpan0Ix)
      .add(ensureBinSpan1Ix)
      .add(initializeIx),
    positionAccount,
  ];
}

function encodeInitializePositionData(
  amountAMax: bigint,
  amountBMax: bigint,
  binIdLower: number,
  slippageBps: number,
  distribution: number[],
): Buffer {
  const vecLength = distribution.length;
  const buffer = Buffer.alloc(1 + 8 + 8 + 4 + 4 + 2 + vecLength * 2);
  let offset = 0;
  buffer.writeUInt8(CLMMInstruction.InitializePosition, offset++); // Discriminant
  buffer.writeBigUInt64LE(amountAMax, offset);
  offset += 8;
  buffer.writeBigUInt64LE(amountBMax, offset);
  offset += 8;
  buffer.writeInt32LE(binIdLower, offset);
  offset += 4;
  buffer.writeInt32LE(vecLength, offset);
  offset += 4;
  buffer.writeUInt16LE(slippageBps, offset);
  offset += 2;
  distribution.forEach((v) => {
    buffer.writeUInt16LE(v, offset);
    offset += 2;
  });
  return buffer;
}
