use laravel::db::Transaction;

/// Create the order, payment, refund, discount, and event tables.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lecibangkok_orders", |table| {
            table.id();
            table.string("key").length(64).unique();
            table.big_integer("outlet_id");
            table.big_integer("register_id");
            table.big_integer("shift_id");
            table.big_integer("customer_contact_id").nullable();
            table.big_integer("member_id").nullable();
            table.string("status").length(32);
            table.string("channel").length(32);
            table.string("currency").length(3);
            table.big_integer("subtotal").default(0);
            table.big_integer("discount_total").default(0);
            table.big_integer("service_total").default(0);
            table.big_integer("tax_total").default(0);
            table.big_integer("rounding_total").default(0);
            table.big_integer("grand_total").default(0);
            table.big_integer("paid_total").default(0);
            table.big_integer("change_total").default(0);
            table.big_integer("points_earned").default(0);
            table.big_integer("points_redeemed").default(0);
            table.string("notes").length(255).nullable();
            table.timestamp("opened_at");
            table.timestamp("confirmed_at").nullable();
            table.timestamp("paid_at").nullable();
            table.timestamp("fulfilled_at").nullable();
            table.timestamp("voided_at").nullable();
            table.timestamps();

            table.index(["outlet_id"]);
            table.index(["shift_id"]);
            table.index(["status"]);
        })
        .await?;

    tx.schema()
        .create("lecibangkok_order_lines", |table| {
            table.id();
            table
                .foreign_id("order_id")
                .references("lecibangkok_orders")
                .cascade_on_delete();
            table.big_integer("product_item_id");
            table.big_integer("variant_id").nullable();
            table.big_integer("recipe_id").nullable();
            table.big_integer("quantity");
            table.big_integer("unit_price");
            table.big_integer("line_subtotal");
            table.big_integer("line_discount").default(0);
            table.big_integer("line_service").default(0);
            table.big_integer("line_tax").default(0);
            table.big_integer("line_total").default(0);
            table.string("status").length(32);
            table.string("notes").length(255).nullable();
            table.timestamps();

            table.index(["order_id"]);
        })
        .await?;

    tx.schema()
        .create("lecibangkok_line_modifiers", |table| {
            table.id();
            table
                .foreign_id("line_id")
                .references("lecibangkok_order_lines")
                .cascade_on_delete();
            table.big_integer("modifier_id");
            table.big_integer("quantity").default(1);
            table.big_integer("price_delta");
            table.timestamp("created_at");

            table.index(["line_id"]);
        })
        .await?;

    tx.schema()
        .create("lecibangkok_payments", |table| {
            table.id();
            table
                .foreign_id("order_id")
                .references("lecibangkok_orders")
                .cascade_on_delete();
            table.string("method").length(32);
            table.big_integer("amount");
            table.string("currency").length(3);
            table.string("reference").length(255).nullable();
            table.string("status").length(32);
            table.timestamp("paid_at");
            table.string("idempotency_key").length(191).nullable().unique();
            table.timestamp("created_at");

            table.index(["order_id"]);
        })
        .await?;

    tx.schema()
        .create("lecibangkok_refunds", |table| {
            table.id();
            table
                .foreign_id("order_id")
                .references("lecibangkok_orders")
                .cascade_on_delete();
            table.big_integer("payment_id").nullable();
            table.big_integer("amount");
            table.string("reason").length(255);
            table.string("status").length(32);
            table.timestamp("refunded_at").nullable();
            table.string("idempotency_key").length(191).nullable().unique();
            table.timestamp("created_at");

            table.index(["order_id"]);
        })
        .await?;

    tx.schema()
        .create("lecibangkok_order_discounts", |table| {
            table.id();
            table
                .foreign_id("order_id")
                .references("lecibangkok_orders")
                .cascade_on_delete();
            table.big_integer("coupon_id").nullable();
            table.string("code").length(64).nullable();
            table.big_integer("amount");
            table.string("currency").length(3);
            table.big_integer("redemption_id").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamp("created_at");

            table.index(["order_id"]);
        })
        .await?;

    tx.schema()
        .create("lecibangkok_order_events", |table| {
            table.id();
            table
                .foreign_id("order_id")
                .references("lecibangkok_orders")
                .cascade_on_delete();
            table.string("kind").length(32);
            table.json("payload").nullable();
            table.timestamp("created_at");

            table.index(["order_id"]);
        })
        .await
}
