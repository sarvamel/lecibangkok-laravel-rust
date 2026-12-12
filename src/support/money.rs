use dukupalembang_laravel::Money;

use crate::support::currency;

pub(crate) fn money(amount: i64, code: &str) -> Money {
    Money::new(amount, currency(code))
}
