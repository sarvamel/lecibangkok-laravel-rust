use crate::error::LeciResult;
use crate::support::money;

pub(crate) fn allocate(total: i64, weights: &[i64], code: &str) -> LeciResult<Vec<i64>> {
    let parts = money(total, code).allocate(weights)?;

    Ok(parts.into_iter().map(|part| part.amount()).collect())
}
