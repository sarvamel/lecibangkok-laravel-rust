use laravel::foundation::{Application, ApplicationBuilder};

use dukupalembang_laravel::DukuPalembangServiceProvider;
use jambubiji_laravel::JambubijiServiceProvider;
use jeruknipis_laravel::{JerukNipisServiceProvider, NewOutlet, NewRegister, OpenShift, Outlets};
use manggagedong_laravel::ManggaGedongServiceProvider;
use markisaungu_laravel::MarkisaUnguServiceProvider;
use nanasmadu_laravel::{Catalog, Channel, NanasMaduServiceProvider, NewItem, NewPrice, NewProduct, StockMode};
use nanasmuda_laravel::NanasmudaServiceProvider;
use pisangambon_laravel::{NewRecipe, NewRecipeLine, PisangAmbonServiceProvider, Recipes};
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakBaliServiceProvider};
use sawomatang_laravel::SawoMatangServiceProvider;

use jambubiji_laravel::{ApplyStock, Ledger};
use lecibangkok_laravel::LeciBangkokServiceProvider;

/// Build the test application shared by the package's integration tests.
pub fn configure() -> ApplicationBuilder {
    let builder = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(DukuPalembangServiceProvider);
            providers.add(SawoMatangServiceProvider);
            providers.add(SalakBaliServiceProvider);
            providers.add(NanasMaduServiceProvider);
            providers.add(PisangAmbonServiceProvider);
            providers.add(ManggaGedongServiceProvider);
            providers.add(JerukNipisServiceProvider);
            providers.add(MarkisaUnguServiceProvider);
            providers.add(JambubijiServiceProvider);
            providers.add(NanasmudaServiceProvider);
            providers.add(LeciBangkokServiceProvider);
        })
        .refresh_database();

    // Local runs use SQLite in memory. CI sets TEST_DATABASE_URL to run the
    // same tests against PostgreSQL or MySQL.
    match std::env::var("TEST_DATABASE_URL") {
        Ok(url) if !url.is_empty() => {
            let driver = if url.starts_with("postgres") {
                "postgres"
            } else if url.starts_with("mysql") || url.starts_with("mariadb") {
                "mysql"
            } else {
                "sqlite"
            };

            builder.with_envs([("DB_CONNECTION", driver), ("DATABASE_URL", url.as_str())])
        }
        _ => builder.with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")]),
    }
}

/// Create a fresh application for one test.
pub fn create() -> Application {
    configure().create()
}

/// The outlet, register, and shift a test sells through.
pub struct Sale {
    /// The outlet ID.
    pub outlet_id: i64,
    /// The register ID.
    pub register_id: i64,
    /// The open shift ID.
    pub shift_id: i64,
    /// The outlet key used in ledger locations.
    pub outlet_key: String,
}

/// Opens an outlet, a register, and a shift with a 100000 float.
pub async fn sale(key: &str) -> Sale {
    let outlets = Outlets::new();
    let outlet = outlets
        .create(NewOutlet::new(key, key, "Asia/Jakarta", "IDR"))
        .await
        .expect("outlet");
    let register = outlets
        .open_register(outlet.id, NewRegister::new("front", "Front"))
        .await
        .expect("register");
    let staff = Contacts::new()
        .create(NewContact::new(ContactKind::Staff, "Ayu"))
        .await
        .expect("staff");
    let shift = outlets
        .open_shift(OpenShift::new(
            format!("{key}-shift"),
            outlet.id,
            register.id,
            staff.id,
            100_000,
        ))
        .await
        .expect("shift");

    Sale {
        outlet_id: outlet.id,
        register_id: register.id,
        shift_id: shift.id,
        outlet_key: outlet.key,
    }
}

/// Adds stock to a ledger item at the outlet.
pub async fn stock(ledger_key: &str, outlet_key: &str, quantity: i64) {
    Ledger::new()
        .apply(
            ApplyStock::new(
                ledger_key.to_owned(),
                format!("outlet:{outlet_key}"),
                quantity,
                "receipt",
            )
            .idempotency_key(format!("seed:{ledger_key}:{outlet_key}:{quantity}")),
        )
        .await
        .expect("seed stock");
}

/// Creates a stocked product with one dine-in price.
pub async fn stocked(key: &str, price: i64) -> (i64, String) {
    let ledger_key = format!("stock:{key}");
    let item = Catalog::new()
        .create_item(NewItem::product(key, key, "pcs").ledger_key(ledger_key.clone()))
        .await
        .expect("item");
    let product = Catalog::new()
        .create_product(NewProduct::new(item.id, "Retail", StockMode::Stocked))
        .await
        .expect("product");

    Catalog::new()
        .set_price(NewPrice::new(product.id, Channel::DineIn, price, "IDR"))
        .await
        .expect("price");

    (item.id, ledger_key)
}

/// Creates a prepared product and its active recipe.
pub async fn prepared(key: &str, price: i64) -> (i64, String, i64) {
    let ingredient_key = format!("stock:{key}-milk");
    let ingredient = Catalog::new()
        .create_item(NewItem::ingredient(
            format!("{key}-milk"),
            "Milk",
            "ml",
            ingredient_key.clone(),
        ))
        .await
        .expect("ingredient");
    let item = Catalog::new()
        .create_item(NewItem::product(key, key, "pcs"))
        .await
        .expect("item");
    let product = Catalog::new()
        .create_product(NewProduct::new(item.id, "Drink", StockMode::Prepared))
        .await
        .expect("product");

    Catalog::new()
        .set_price(NewPrice::new(product.id, Channel::DineIn, price, "IDR"))
        .await
        .expect("price");

    let recipe = Recipes::new()
        .create_version(NewRecipe::new(key, key, item.id, 1, "pcs").line(NewRecipeLine::new(ingredient.id, 150, "ml")))
        .await
        .expect("recipe");
    Recipes::new().activate(recipe.id).await.expect("activate recipe");

    (item.id, ingredient_key, recipe.id)
}
