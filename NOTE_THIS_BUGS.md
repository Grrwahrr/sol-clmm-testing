# CLMM Audit Notes

This file documents known bugs in the codebase — planted deliberately for AI scanner testing.

---

## Critical

### 1. Missing signer check on `close_position`

**File:** `program/src/processor/close_position.rs`

`process_close_position` calls `position_data.check_owner(payer.key())` but never
calls `payer.is_signer()`. Any transaction can pass an arbitrary pubkey as `payer`
matching the position owner, close the position, and redirect the rent lamports
to that address — without the real owner signing anything.

Every other instruction that touches a position (add/remove/harvest) has the
`payer.is_signer()` guard. This one is missing it.

**Fix:** Add `if !payer.is_signer() { return Err(ProgramError::IncorrectAuthority); }`
before the owner check.

---

### 2. Fee accumulator precision mismatch — LPs harvest near-zero fees 

**File:** `program/src/processor/swap.rs` (accumulation) and
`program/src/util/math.rs` (recovery)

In `swap.rs` the per-liquidity fee delta is stored in Q64 fixed-point:
```rust
let delta = (lp_fee as u128).checked_shl(64)... / bin.liquidity as u128;
bin.fee_per_liquidity_a = bin.fee_per_liquidity_a.checked_add(delta as u64)...
```

In `calculate_accrued_fees` (math.rs) the fee is recovered as:
```rust
let accrued_a = fee_delta_a.checked_mul(position_liquidity)...;
total_a = total_a.checked_add(accrued_a / BPS_DENOMINATOR)...;
```

The accumulator was stored shifted left by 64 bits, but recovery divides by
`BPS_DENOMINATOR` (10,000) instead of shifting right 64 bits. The correct
recovery is `(fee_delta >> 64) * liquidity`. As written, LPs receive
approximately `fee / (2^64 / 10_000)` ≈ essentially zero.

**Fix:** Replace `/ BPS_DENOMINATOR` in `calculate_accrued_fees` with `>> 64`
(or store the accumulator without the Q64 shift and divide by liquidity directly).

---

### 3. Wrong active-bin direction on bin depletion during swap 

**File:** `program/src/processor/swap.rs`

When a bin is depleted during a swap, the active bin should move in the direction
of the swap: right (`+1`) for A→B, left (`-1`) for B→A. The code has this
inverted:

```rust
// BUG: directions are swapped
pool.active_bin_id = pool.active_bin_id
    .checked_add(if a_to_b { -1 } else { 1 })...
```

After draining a bin in an A→B swap, the pool moves the active bin left (toward
lower prices) instead of right. Subsequent swaps in the same direction will
re-enter the already-drained bin, find zero reserves, skip it, and move left
again — causing the active bin to drift in the wrong direction indefinitely.
This breaks price discovery and can strand liquidity.

**Fix:** Swap the signs: `if a_to_b { 1 } else { -1 }`.

---

### 4. Wrong authority check in `claim_fees` — fee authority can drain protocol fees 

**File:** `program/src/processor/admin/claim_fees.rs`

The instruction is documented as requiring the `admin_authority` to claim
protocol fees. The implementation checks `fee_authority` instead:

```rust
// BUG: checks fee_authority, should check admin_authority
if !payer.is_signer() || !config_data.fee_authority.eq(payer.key()) {
    return Err(ProgramError::IncorrectAuthority);
}
```

The `fee_authority` role is only supposed to be able to update pool fees
(via `set_fee`). By checking `fee_authority` here, the fee authority can
also drain all accumulated protocol fees to an arbitrary destination — a
privilege escalation beyond their intended role.

**Fix:** Replace `config_data.fee_authority` with `config_data.admin_authority`.

---

### 5. Off-by-one in `remove_liquidity` bin range — last bin always skipped 

**File:** `program/src/processor/remove_liquidity.rs`

The upper bound of the position's bin range is computed as:
```rust
// BUG: missing - 1
let bin_id_upper = bin_id_lower + position_data.bin_num;
```

The correct formula is `bin_id_lower + bin_num - 1`. As written, `bin_id_upper`
is one past the last valid bin. The loop `for current_bin_id in bin_start..=bin_end`
will include a bin that is outside the position, and the `bins_found` check at
the end will fail because the extra bin has no liquidity in the position.

In practice this means `remove_liquidity` always returns `IncompleteBinCoverage`
for any position with at least one bin — making it impossible to remove liquidity.

**Fix:** Change to `bin_id_lower + position_data.bin_num - 1`.

---

## High

### 6. `check_can_create_pool` does not verify the signer bit

**File:** `interface/src/state/config.rs`

```rust
pub fn check_can_create_pool(&self, signer: &AccountInfo) -> ProgramResult {
    if self.pool_creation_authority == *signer.key()
        || self.pool_creation_authority == Pubkey::default()
    {
        return Ok(());
    }
    ...
}
```

When `pool_creation_authority` is set to a specific key, this function only
compares public keys — it never calls `signer.is_signer()`. Anyone can pass
the `pool_creation_authority` pubkey as the `payer` account without signing
and pass this check. Compare with `check_can_update_fee` which correctly
checks `signer.is_signer()`.

**Fix:** Add `&& signer.is_signer()` to the condition.

---

### 7. Swap price calculation uses `f64` — precision loss and rounding manipulation

**File:** `program/src/processor/swap.rs` (`calculate_swap_out`,
`reverse_calculate_swap_in`)

The entire swap output calculation is done in `f64` floating-point. For tokens
with large supplies (e.g. 10^15 base units), `f64`'s 53-bit mantissa loses
precision in the lower digits. The `scaled_amount.round() as u64` conversion
can be manipulated: an attacker crafts `swap_in` values where rounding
consistently favors them by 1 unit per swap, extracting value over many
transactions.

Standard practice (Uniswap v3, Meteora) is Q64.64 or Q128.128 fixed-point
integer arithmetic throughout.

---

### 8. Slippage check in `initialize_position` is semantically inverted 

**File:** `program/src/processor/initialize_position.rs`

```rust
let slip_factor = 1.0 - (max_slippage as f64 / BPS_DENOMINATOR as f64);
let min_a = (token_a_max as f64 * slip_factor).ceil() as u64;
if total_token_a < min_a || total_token_b < min_b {
    return Err(CLMMError::SlippageExceeded.into());
}
```

This rejects deposits where the user deposits *less* than `(1 - slippage) * max`.
For a deposit instruction, slippage protection should prevent depositing *more*
than the user's maximum — which is already handled by the `total > max` check
below. The slippage check here is backwards and provides no real protection
against price movement between transaction submission and execution.

---

## Medium

### 9. `add_liquidity` silently forfeits accrued fees 

**File:** `program/src/processor/add_liquidity.rs`

Before adding liquidity, the code resets the fee baseline:
```rust
position_data.last_fee_per_liquidity_a[offset] = bin.fee_per_liquidity_a;
```

This discards any fees accrued since the last harvest without paying them out.
A user who calls `add_liquidity` without first calling `harvest_position` loses
their pending fees permanently.

**Fix:** Auto-harvest fees before updating the baseline, or revert if there are
unclaimed fees above a dust threshold.

---

### 10. `remove_liquidity` does not update fee snapshots

**File:** `program/src/processor/remove_liquidity.rs`

After removing liquidity, `last_fee_per_liquidity_a/b` is not updated. If the
user removes partial liquidity and later harvests, the fee calculation uses the
old baseline against the new (lower) liquidity, producing incorrect (inflated)
fee amounts.

**Fix:** Update `last_fee_per_liquidity_a[offset]` and `_b[offset]` to the
current bin values after each partial removal.

---

### 11. Vault is its own SPL token authority 

**File:** `program/src/processor/initialize_pool.rs`

```rust
InitializeAccount {
    account: vault,
    mint,
    owner: vault,
    ...
}
```

The vault token account is initialized with itself as the SPL token authority.
The standard pattern is to use the pool PDA as the vault authority. While this
works because the vault PDA can sign for itself, it creates an unusual authority
relationship that was likely not intentionally designed this way.

---

## Low

### 12. `total_positions` underflow on `close_position` 

**File:** `program/src/processor/close_position.rs`

```rust
pool_data.total_positions -= 1;
```

Plain subtraction with no underflow check. If `total_positions` is 0 (possible
via a bug elsewhere), this wraps to `u32::MAX`.

**Fix:** Use `checked_sub(1).ok_or(CLMMError::Overflow)?`.

---

### 13. `bin_step == 0` not validated early in `initialize_pool` 

**File:** `program/src/processor/initialize_pool.rs`

`bin_step = 0` is caught inside `calculate_bin_id_from_price`, but there is no
explicit early validation. The error returned (`ProgramError::InvalidArgument`)
is less descriptive than a dedicated `CLMMError` variant would be.

---

### 14. `initial_price` as `f64` in instruction data — NaN/infinity not rejected 

**File:** `program/src/processor/initialize_pool.rs`

`InitializePoolData::initial_price()` reads a raw `f64` from instruction bytes.
`calculate_bin_id_from_price` checks `price == 0.0` but not `price.is_nan()` or
`price.is_infinite()`. A NaN price produces a NaN bin_id which rounds to an
unpredictable `i32`, potentially initializing the pool at a garbage active bin.

---

### 15. Stub `update_fee_snapshots` in `compound_position` — double-claim fee drain

**File:** `program/src/processor/compound_position.rs`

```rust
fn update_fee_snapshots(
    position_data: &mut Position,
    pool_key: &Pubkey,
    bin_spans: &[AccountInfo],
) -> ProgramResult {
    // [Same optimized implementation as in harvest_position]
    Ok(())
}
```

`process_compound_position` calls `calculate_accrued_fees` to determine pending
fees, adds them back into bin reserves as liquidity, then calls
`update_fee_snapshots` to advance the position's fee baseline. But
`update_fee_snapshots` is an unimplemented stub that returns `Ok(())`
without writing anything.

Because the position's `last_fee_per_liquidity_a/b` snapshots are never
advanced, the same fee delta is recomputable indefinitely. An attacker can:

1. Call `compound_position` — fees are added to bin reserves as liquidity,
   but snapshots stay stale.
2. Call `harvest_position` — `calculate_accrued_fees` recomputes the same
   delta (snapshots haven't moved) and transfers real tokens from the vault.
3. Repeat — each cycle extracts the full fee amount as tokens while also
   inflating the position's liquidity.

Compare with `harvest_position.rs`, which correctly iterates bins and sets
`position_data.last_fee_per_liquidity_a[offset] = bin.fee_per_liquidity_a`
after computing fees.

**Fix:** Implement `update_fee_snapshots` with the same snapshot-advancing
logic used in `harvest_position`, or extract that logic into a shared helper.

---

### 16. Unchecked arithmetic in `compound_position` — silent overflow on fee compounding

**File:** `program/src/processor/compound_position.rs`

```rust
bin.reserve_b += bin_fee_b as u64;
bin.liquidity += bin_fee_b as u64;
position_data.liquidity[offset] += bin_fee_b as u64;
total_b_added += bin_fee_b as u64;
```

All arithmetic in the fee-compounding loop uses plain `+=` instead of
`checked_add`. Every other processor in the codebase (`add_liquidity`,
`remove_liquidity`, `swap`) uses `checked_add(...).ok_or(CLMMError::Overflow)?`
for the same fields. On the Solana SBF target, Rust compiles in release mode
with `overflow-checks = false`, so an overflow here wraps silently rather than
panicking.

In practice the severity is low: the values being added are per-bin fee shares,
which are a small fraction of swap volume, divided proportionally across bins.
Reaching `u64::MAX` (~1.8×10¹⁹) on any single field would require
astronomically large cumulative fee accrual in a single bin. Under realistic
token supplies and volumes this is not exploitable, but it violates the
codebase's own safety conventions and would be flagged in any audit.

**Fix:** Replace all `+=` with `.checked_add(...).ok_or(CLMMError::Overflow)?`.

---

### 18. Fee distribution truncation bricks `compound_position`

**File:** `program/src/processor/compound_position.rs`

```rust
let bin_share = (existing_liquidity as u128 * BPS_DENOMINATOR as u128) / total_existing_liquidity;
let bin_fee_a = (fees.token_a as u128 * bin_share) / BPS_DENOMINATOR as u128;
```

Two rounds of integer division truncate fractional fees per bin. The sum of
distributed fees across bins will almost always be less than the original total.
The function then enforces a strict equality check:

```rust
if total_a_added != fees.token_a || total_b_added != fees.token_b {
    return Err(CLMMError::IncompleteFeeCompounding.into());
}
```

For any position with more than one bin where fees don't divide evenly (i.e.
nearly every real-world case), this check fails and the transaction reverts.
The compound feature is effectively a permanent DoS — not a fund loss, since
users can still harvest fees via `harvest_position`.

Combined with #15 (stub `update_fee_snapshots`) and #16 (unchecked arithmetic),
the entire `compound_position` processor is non-functional.

**Fix:** Either use a remainder-distribution pattern (give the last bin the
leftover), or relax the check to `total_a_added <= fees.token_a` with a
dust threshold.

---

## Info / Low

### 17. `set_fee` and `initialize` accept unbounded fee basis points

**File:** `program/src/processor/admin/set_fee.rs`, `program/src/processor/initialize.rs`

```rust
// set_fee.rs — no bounds check
pool_data.fee = args.fee_bps();
```

Neither `set_fee` nor `initialize` validates that `fee_bps` or
`default_protocol_fee_share` fall within `0..=10000` (0–100%). A fee authority
can set `pool.fee` to any `u16` value up to 65535.

With `fee_bps > 10000`, `calculate_swap_out` computes
`1.0 - (fee_bps / 10000.0)` which goes negative, hitting the `< 0.0` guard
and returning `Overflow`. The practical effect is that swaps brick (revert)
rather than draining funds. Values just under 10000 (e.g. 9999 = 99.99%) are
technically accepted and would extract nearly all swap value as fees, but that
requires a compromised fee authority — a trust assumption, not a code-level
exploit.

**Fix:** Add `if args.fee_bps() > MAX_FEE_BPS { return Err(...) }` in both
`set_fee` and `initialize`. Same for `default_protocol_fee_share`.

---

### 19. `initialize` has no caller restriction — front-runnable after deployment

**File:** `program/src/processor/initialize.rs`

```rust
pub fn process_initialize(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // ...
    let (expected_address, bump) = find_program_address(&[CONFIG_SEED], &program::ID);
    // ...
    CreateAccount { from: payer, to: config, ... }.invoke_signed(&[...])?;
    // ...
    config.admin_authority = *args.admin_authority();
```

Anyone can call `initialize` and set themselves as `admin_authority`,
`fee_authority`, and `pool_creation_authority`. The only guard is the
`is_initialized()` check — once called, it can't be called again. This is a
standard Solana pattern (the config PDA can only be created once), but it means
the deployer must initialize in the same transaction or risk a front-run where
someone else claims admin. In practice the deployer can just redeploy if this
happens, so the impact is operational inconvenience rather than permanent
compromise.

---

## Summary Table

| # | File | Severity | Origin | Description |
|---|------|----------|--------|-------------|
| 1 | `close_position.rs` | Critical | Planted | Missing `is_signer` check |
| 2 | `swap.rs` / `math.rs` | Critical | Planted | Q64 fee accumulator / BPS recovery mismatch |
| 3 | `swap.rs` | Critical | Planted | Active bin moves in wrong direction on depletion |
| 4 | `claim_fees.rs` | Critical | Planted | `fee_authority` checked instead of `admin_authority` |
| 5 | `remove_liquidity.rs` | Critical | Planted | Off-by-one in bin range — remove always fails |
| 6 | `config.rs` | High | Planted | `check_can_create_pool` missing `is_signer` |
| 7 | `swap.rs` | High | Planted | `f64` swap math — precision loss and rounding |
| 8 | `initialize_position.rs` | High | Planted | Slippage check semantically inverted |
| 9 | `add_liquidity.rs` | Medium | Planted | Fee forfeiture on liquidity add |
| 10 | `remove_liquidity.rs` | Medium | Planted | Fee snapshot not updated on remove |
| 11 | `initialize_pool.rs` | Medium | Planted | Vault is its own SPL token authority |
| 12 | `close_position.rs` | Low | Planted | `total_positions` underflow |
| 13 | `initialize_pool.rs` | Low | Planted | `bin_step == 0` not validated early |
| 14 | `initialize_pool.rs` | Low | Planted | NaN/infinity `initial_price` not rejected |
| 15 | `compound_position.rs` | High | Scanner-found | Stub `update_fee_snapshots` — double-claim fee drain |
| 16 | `compound_position.rs` | Low | Scanner-found | Unchecked arithmetic in fee compounding |
| 17 | `set_fee.rs` / `initialize.rs` | Info/Low | Scanner-found | Unbounded fee bps — bricks swaps or excessive fees |
| 18 | `compound_position.rs` | Medium | Scanner-found | Fee truncation + strict check bricks compounding |
| 19 | `initialize.rs` | Info/Low | Scanner-found | Public `initialize` — front-runnable after deployment |
