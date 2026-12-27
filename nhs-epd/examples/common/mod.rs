use nhs_epd::Decimal;

/// Decimal can round when aligning scales, even with checked_add. Require
/// every intermediate sum to fit at the finer of its two input scales.
pub fn add(a: Decimal, b: Decimal) -> Result<Decimal, &'static str> {
    let sum = a.checked_add(b).ok_or("decimal total overflow")?;
    if sum.scale() < a.scale().max(b.scale()) {
        return Err("decimal total would lose precision");
    }
    Ok(sum)
}
