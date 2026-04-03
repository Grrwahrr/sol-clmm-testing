//! Utility functions and constants for CLMM calculations.

use pinocchio::program_error::ProgramError;

/// The denominator for basis point calculations (1 basis point = 1 / 10,000).
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Number of bins contained in each `BinArray` (span).
pub const BINS_PER_SPAN: usize = 200;

/// Given a `bin_id`, returns the starting bin index of its span.
///
/// Bins are grouped into spans of size [`BINS_PER_SPAN`]. This function
/// uses Euclidean division to map any `bin_id` to the lower bound of its span.
///
/// # Parameters
/// - `bin_id`: The global bin identifier (can be negative).
///
/// # Returns
/// The index of the first bin in the span containing `bin_id`.
///
/// # Examples
/// ```
/// let span_start = bin_span_index(250);  // with BINS_PER_SPAN = 200
/// assert_eq!(span_start, 200);
/// let span_start_neg = bin_span_index(-50);
/// assert_eq!(span_start_neg, -200);
/// ```
#[inline(always)]
pub fn bin_span_index(bin_id: i32) -> i32 {
    let span = BINS_PER_SPAN as i32;
    bin_id.div_euclid(span) * span
}

/// Calculates the `bin_id` corresponding to a given price and `bin_step`.
///
/// Each bin represents a price level according to an exponential grid:
/// `price = (1 + step)ᵇᶦⁿ⁻ᶦᵈ`, where `step = bin_step / BPS_DENOMINATOR`.
/// This function inverts that relationship by taking natural logarithms.
///
/// # Parameters
/// - `price`: The target price (must be > 0).
/// - `bin_step`: The fee-based step size in basis points (must be > 0).
///
/// # Returns
/// - `Ok(bin_id)`: The nearest integer bin index for the price.
/// - `Err(ProgramError::InvalidArgument)`: If `price == 0` or `bin_step == 0`.
///
/// # Errors
/// Returns `ProgramError::InvalidArgument` when inputs are zero to prevent
/// division by zero or log-of-zero errors.
///
/// # Examples
/// ```
/// let bin_id = calculate_bin_id_from_price(1.2, 30).unwrap();
/// // bin_id corresponds to price ≈ 1.2 with a 0.3% step
/// ```
#[inline(always)]
pub fn calculate_bin_id_from_price(price: f64, bin_step: u16) -> Result<i32, ProgramError> {
    if bin_step == 0 || price == 0f64 {
        return Err(ProgramError::InvalidArgument);
    }

    let step = bin_step as f64 / BPS_DENOMINATOR as f64;
    let id = (price.ln() / (1.0 + step).ln()).round() as i32;
    Ok(id)
}

/// Calculates the price represented by a given `bin_id` and `bin_step`.
///
/// Implements the formula:
/// `price = (1 + step)ᵇᶦⁿ⁻ᶦᵈ`, where `step = bin_step / BPS_DENOMINATOR`.
///
/// # Parameters
/// - `bin_id`: The bin index.
/// - `bin_step`: The fee-based step size in basis points (must be > 0).
///
/// # Returns
/// - `Ok(price)`: The price corresponding to `bin_id`.
/// - `Err(ProgramError::InvalidInstructionData)`: If `bin_step == 0`.
///
/// # Errors
/// Returns `ProgramError::InvalidInstructionData` when `bin_step` is zero
/// to avoid invalid exponentiation.
///
/// # Examples
/// ```
/// let price = calculate_price_from_bin_id(100, 25).unwrap();
/// // price corresponds to a 0.25% step raised to the 100th power
/// ```
#[inline(always)]
pub fn calculate_price_from_bin_id(bin_id: i32, bin_step: u16) -> Result<f64, ProgramError> {
    if bin_step == 0 {
        return Err(ProgramError::InvalidInstructionData);
    }

    let step = bin_step as f64 / BPS_DENOMINATOR as f64;
    Ok((1.0 + step).powi(bin_id))
}
