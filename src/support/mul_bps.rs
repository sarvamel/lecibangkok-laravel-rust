use dukupalembang_laravel::Rounding;

use crate::error::LeciResult;
use crate::support::money;

pub(crate) fn mul_bps(value: i64, basis_points: i64, code: &str) -> LeciResult<i64> {
    let money = money(value, code);

    Ok(money.mul_bps(basis_points, Rounding::HalfUp)?.amount())
}
