import { BINS_PER_SPAN } from "./constants";

export function toLeBytes(num: number): Buffer {
  const buffer = Buffer.alloc(4);
  buffer.writeInt32LE(num, 0);
  return buffer;
}

export function calculateBinIdFromPrice(
  price: number,
  binStep: number,
): number {
  if (binStep === 0 || price <= 0) {
    throw new Error(
      "Invalid arguments: binStep cannot be 0 and price must be positive",
    );
  }

  const step = binStep / 10000;
  return Math.round(Math.log(price) / Math.log(1 + step));
}

export function calculatePriceFromBinId(
  binId: number,
  binStep: number,
): number {
  if (binStep === 0) {
    throw new Error("Invalid binStep: cannot be 0");
  }

  const step = binStep / 10000;
  return Math.pow(1 + step, binId);
}

export function binSpanIndex(binId: number): number {
  const span = BINS_PER_SPAN;
  return Math.sign(binId) * Math.floor(Math.abs(binId) / span) * span;
}
