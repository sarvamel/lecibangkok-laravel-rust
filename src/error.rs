/// A `Result` whose error is [`LeciError`].
pub type LeciResult<T> = Result<T, LeciError>;

/// Why a cashier operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum LeciError {
    /// A key, reference, or reason was empty or too long.
    #[error("invalid value `{value}`")]
    InvalidValue {
        /// The rejected value.
        value: String,
    },
    /// A quantity was zero or negative.
    #[error("invalid quantity {0}")]
    InvalidQuantity(i64),
    /// An amount was zero or negative.
    #[error("invalid amount {0}")]
    InvalidAmount(i64),
    /// The currency code was not three ASCII uppercase letters.
    #[error("invalid currency `{currency}`: {reason}")]
    InvalidCurrency {
        /// The rejected code.
        currency: String,
        /// Why the currency package rejected it.
        reason: String,
    },
    /// Two amounts used different currencies.
    #[error("currency mismatch: expected {expected}, found {found}")]
    CurrencyMismatch {
        /// The expected code.
        expected: String,
        /// The code that arrived.
        found: String,
    },
    /// A key already belongs to another row.
    #[error("key `{key}` already exists")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
    },
    /// No order has this ID.
    #[error("order {0} does not exist")]
    OrderNotFound(i64),
    /// No order line has this ID.
    #[error("order line {0} does not exist")]
    LineNotFound(i64),
    /// No payment has this ID.
    #[error("payment {0} does not exist")]
    PaymentNotFound(i64),
    /// The order is not in a state that allows the action.
    #[error("order {id} is {status} and cannot {action}")]
    InvalidStatus {
        /// The order ID.
        id: i64,
        /// The current status.
        status: String,
        /// The rejected action.
        action: String,
    },
    /// The order has no active lines.
    #[error("order {0} has no lines")]
    EmptyOrder(i64),
    /// No product has this item ID.
    #[error("product for item {0} does not exist")]
    ProductNotFound(i64),
    /// The product is not active.
    #[error("product {0} is not active")]
    ProductInactive(i64),
    /// No variant has this ID.
    #[error("variant {0} does not exist")]
    VariantNotFound(i64),
    /// No modifier has this ID.
    #[error("modifier {0} does not exist")]
    ModifierNotFound(i64),
    /// No outlet has this ID.
    #[error("outlet {0} does not exist")]
    OutletNotFound(i64),
    /// No register has this ID.
    #[error("register {0} does not exist")]
    RegisterNotFound(i64),
    /// The register belongs to another outlet.
    #[error("register {register} does not belong to outlet {outlet}")]
    RegisterOutletMismatch {
        /// The register ID.
        register: i64,
        /// The outlet ID.
        outlet: i64,
    },
    /// No shift has this ID.
    #[error("shift {0} does not exist")]
    ShiftNotFound(i64),
    /// The shift belongs to another register.
    #[error("shift {shift} does not run on register {register}")]
    ShiftRegisterMismatch {
        /// The shift ID.
        shift: i64,
        /// The register ID.
        register: i64,
    },
    /// The shift is already closed.
    #[error("shift {0} is closed")]
    ShiftClosed(i64),
    /// A payment exceeds what the order still owes.
    #[error("payment {amount} exceeds the remaining {remaining}")]
    Overpayment {
        /// The rejected payment.
        amount: i64,
        /// The amount still owed.
        remaining: i64,
    },
    /// A refund exceeds what remains refundable.
    #[error("refund {amount} exceeds the remaining {remaining}")]
    OverRefund {
        /// The rejected refund.
        amount: i64,
        /// The amount still refundable.
        remaining: i64,
    },
    /// A prepared line has no pinned recipe version.
    #[error("order line {0} has no recipe")]
    MissingRecipe(i64),
    /// An item that must move stock has no ledger key.
    #[error("item {0} has no ledger key")]
    MissingLedgerKey(i64),
    /// Stock is not enough to complete the movement.
    #[error("not enough stock for `{item}`: {available} available, {required} required")]
    InsufficientStock {
        /// The ledger item key.
        item: String,
        /// The available quantity.
        available: i64,
        /// The required quantity.
        required: i64,
    },
    /// The coupon package failed.
    #[error("the coupon failed: {0}")]
    Coupon(#[from] nanasmuda_laravel::CouponError),
    /// The money package failed.
    #[error("the money failed: {reason}")]
    Money {
        /// Why the money package rejected the value.
        reason: String,
    },
    /// The unit package failed.
    #[error("the unit failed: {0}")]
    Unit(#[from] sawomatang_laravel::SawoError),
    /// The ledger package failed.
    #[error("the ledger failed: {0}")]
    Ledger(#[from] jambubiji_laravel::LedgerError),
    /// The kitchen package failed.
    #[error("the kitchen failed: {0}")]
    Kitchen(#[from] manggagedong_laravel::ManggaError),
    /// The recipe package failed.
    #[error("the recipe failed: {0}")]
    Recipe(#[from] pisangambon_laravel::PisangError),
    /// The loyalty package failed.
    #[error("the loyalty failed: {0}")]
    Loyalty(#[from] markisaungu_laravel::MarkisaError),
    /// The outlet package failed.
    #[error("the outlet failed: {0}")]
    Outlet(#[from] jeruknipis_laravel::JerukError),
    /// The framework failed.
    #[error("the cashier store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for LeciError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

impl From<dukupalembang_laravel::DukuError> for LeciError {
    fn from(error: dukupalembang_laravel::DukuError) -> Self {
        Self::Money {
            reason: error.to_string(),
        }
    }
}

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> LeciResult<T> {
    outcome.map_err(|error| {
        if let Some(error) = error.downcast_ref::<LeciError>() {
            return error.clone();
        }
        if let Some(error) = error.downcast_ref::<nanasmuda_laravel::CouponError>() {
            return LeciError::Coupon(error.clone());
        }
        if let Some(error) = error.downcast_ref::<dukupalembang_laravel::DukuError>() {
            return LeciError::Money {
                reason: error.to_string(),
            };
        }
        if let Some(error) = error.downcast_ref::<sawomatang_laravel::SawoError>() {
            return LeciError::Unit(error.clone());
        }
        if let Some(error) = error.downcast_ref::<jambubiji_laravel::LedgerError>() {
            return LeciError::Ledger(error.clone());
        }
        if let Some(error) = error.downcast_ref::<manggagedong_laravel::ManggaError>() {
            return LeciError::Kitchen(error.clone());
        }
        if let Some(error) = error.downcast_ref::<pisangambon_laravel::PisangError>() {
            return LeciError::Recipe(error.clone());
        }
        if let Some(error) = error.downcast_ref::<markisaungu_laravel::MarkisaError>() {
            return LeciError::Loyalty(error.clone());
        }
        if let Some(error) = error.downcast_ref::<jeruknipis_laravel::JerukError>() {
            return LeciError::Outlet(error.clone());
        }
        LeciError::Database(error)
    })
}
