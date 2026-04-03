import { PublicKey } from "@solana/web3.js";

export const PROGRAM_ID = new PublicKey(
  "GrrdqcmcaJC5j7wv3S6nxyZdFCDDV7ESqyF8J3BW1GJB",
);

export const BIN_SEED = "BIN";
export const CONFIG_SEED = "CONFIG";
export const POOL_SEED = "POOL";
export const POOL_VAULT_SEED = "POOL_VAULT";
export const BINS_PER_SPAN = 200;
export const POSITION_SIZE = 1_280;

export const enum CLMMInstruction {
  Initialize = 0,
  InitializePool = 1,
  InitializePosition = 2,
  EnsureBinSpan = 3,
  AddLiquidity = 4,
  RemoveLiquidity = 5,
  ClosePosition = 6,
  Swap = 7,
  ProposeAdmin = 200,
  AcceptAdmin = 201,
  SetFee = 205,
  UpdateFeeReceiver = 206,
}
