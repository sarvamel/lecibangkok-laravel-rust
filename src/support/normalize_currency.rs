use dukupalembang_laravel::Currency;

use crate::error::{LeciError, LeciResult};

pub(crate) fn normalize_currency(value: &str) -> LeciResult<String> {
    let currency = Currency::new(value.trim(), 0).map_err(|error| LeciError::InvalidCurrency {
        currency: value.to_owned(),
        reason: error.to_string(),
    })?;

    Ok(currency.code().to_owned())
}
