use crate::http::handlers::{catalog, currency_settings, houses};
use crate::models::{
    Category, Debt, DebtPayment, FinancingPayment, House, Loan, LoanPayment, Transaction, TransactionEquivalent, User,
};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(db::FromRow)]
struct MovementLink {
    transaction_id: u64,
    parent_id: u64,
    is_loan: bool,
}

#[derive(db::FromRow)]
struct LoanLink {
    transaction_id: u64,
    loan_id: u64,
}

#[derive(db::FromRow)]
struct FinancingLink {
    transaction_id: u64,
    financing_id: u64,
}

#[laravel::input]
pub struct TransactionInput {
    #[validate(required, max_length(10))]
    kind: String,
    #[validate(required, max_length(150))]
    description: String,
    #[validate(max_length(80))]
    category: Option<String>,
    #[validate(max_length(80))]
    category_key: Option<String>,
    #[validate(max_length(80))]
    element_key: Option<String>,
    amount_cents: i64,
    #[validate(max_length(3))]
    currency: Option<String>,
    recalculate_exchange: Option<bool>,
    #[validate(required, min_length(10), max_length(10))]
    occurred_on: String,
}

impl ValidatesRequest for TransactionInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let transactions = Transaction::query()
        .filter(Transaction::house_id.eq(house.id))
        .order_by(Transaction::occurred_on.desc())
        .order_by(Transaction::id.desc())
        .get()
        .await?;
    let house_id = house.id;
    let links = db::query!(
        "SELECT transaction_id, id AS parent_id, false AS is_loan FROM debts
         WHERE house_id = {house_id} AND transaction_id IS NOT NULL
         UNION ALL
         SELECT p.transaction_id, p.debt_id, false FROM debt_payments p
         JOIN debts d ON d.id = p.debt_id WHERE d.house_id = {house_id}
         UNION ALL
         SELECT p.transaction_id, p.loan_id, true FROM loan_payments p
         JOIN loans l ON l.id = p.loan_id WHERE l.house_id = {house_id} AND p.transaction_id IS NOT NULL"
    )
    .select_as::<MovementLink>()
    .await?;
    let links: HashMap<_, _> = links.into_iter().map(|link| (link.transaction_id, link)).collect();
    let loan_links = db::query!(
        "SELECT transaction_id, id AS loan_id FROM loans WHERE house_id = {house_id}
         UNION ALL SELECT p.transaction_id, p.loan_id FROM loan_payments p
         JOIN loans l ON l.id = p.loan_id WHERE l.house_id = {house_id} AND p.transaction_id IS NOT NULL"
    )
    .select_as::<LoanLink>()
    .await?;
    let loan_ids: HashMap<_, _> = loan_links
        .into_iter()
        .map(|link| (link.transaction_id, link.loan_id))
        .collect();
    let financing_links = db::query!("SELECT p.transaction_id, p.financing_id FROM financing_payments p JOIN financings f ON f.id = p.financing_id WHERE f.house_id = {house_id}")
        .select_as::<FinancingLink>().await?;
    let financing_ids: HashMap<_, _> = financing_links
        .into_iter()
        .map(|link| (link.transaction_id, link.financing_id))
        .collect();
    let mut items = Vec::with_capacity(transactions.len());
    for transaction in &transactions {
        let mut item = currency_settings::movement_json(transaction, &house).await?;
        if let Some(link) = links.get(&transaction.id) {
            item[if link.is_loan { "loan_id" } else { "debt_id" }] = json!(link.parent_id);
        } else if let Some(id) = loan_ids.get(&transaction.id) {
            item["loan_id"] = json!(id);
        } else if let Some(id) = financing_ids.get(&transaction.id) {
            item["financing_id"] = json!(id);
        }
        items.push(item);
    }
    Ok(Json(json!({ "transactions": items })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<TransactionInput>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let category = validate(&form).await?;
    let currency = form.currency.as_deref().unwrap_or(&house.currency).to_ascii_uppercase();
    db::transaction(async |_| {
        let house = currency_settings::lock_house(house.id).await?;
        let quote = currency_settings::quote(&house, &currency, form.amount_cents, &form.occurred_on, true).await?;
        let transaction = create!(Transaction {
            house_id: house.id,
            user_id: auth.id,
            kind: &form.kind,
            description: &form.description,
            category: &category,
            element_key: form.element_key.as_deref(),
            amount_cents: quote.base_amount,
            original_currency: Some(quote.original_currency.as_str()),
            original_amount_cents: Some(quote.original_amount),
            exchange_rate_scaled: Some(quote.rate),
            exchange_rate_on: Some(quote.rate_on.as_str()),
            occurred_on: &form.occurred_on
        })
        .await?;
        currency_settings::save_equivalents(&transaction, &quote).await?;
        Ok(Json(
            json!({ "transaction": currency_settings::movement_json(&transaction, &house).await? }),
        ))
    })
    .await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<TransactionInput>) -> laravel::Result<Json<Value>> {
    let transaction = authorized_transaction(&auth, form.request()).await?;
    let house: House = form.request().model("house").await?;
    let category = validate(&form).await?;
    db::transaction(async |_| {
    let house = currency_settings::lock_house(house.id).await?;
    let id = transaction.id;
    let mut transaction = db::query!("SELECT * FROM transactions WHERE id = {id} FOR UPDATE").select_one_as::<Transaction>().await?.or_abort(404)?;
    let original_currency = transaction.original_currency.as_deref().unwrap_or(&house.currency);
    let original_amount = transaction.original_amount_cents.unwrap_or(transaction.amount_cents);
    let currency = form.currency.as_deref().unwrap_or(original_currency).to_ascii_uppercase();
    let changed = currency != original_currency || form.amount_cents != original_amount || form.occurred_on != transaction.occurred_on;
    let snapshots = TransactionEquivalent::query().filter(TransactionEquivalent::transaction_id.eq(transaction.id)).get().await?;
    if changed && (house.multicurrency.unwrap_or(false) || original_currency != house.currency || snapshots.iter().any(|item| item.currency != house.currency)) && form.recalculate_exchange != Some(true) { laravel::validation::invalid!(recalculate_exchange => "Confirma la actualización de tasas al modificar importe, moneda o fecha."); }
    let prior_foreign = !house.multicurrency.unwrap_or(false) && currency == original_currency && original_currency != house.currency;
    let quote = if changed { Some(currency_settings::quote(&house, &currency, form.amount_cents, &form.occurred_on, !prior_foreign).await?) } else { None };
    let base_amount = quote.as_ref().map_or(transaction.amount_cents, |q| q.base_amount);
    let original_currency = quote.as_ref().map(|q| q.original_currency.clone()).or(transaction.original_currency.clone());
    let original_amount_cents = quote.as_ref().map(|q| q.original_amount).or(transaction.original_amount_cents);
    let exchange_rate_scaled = quote.as_ref().map(|q| q.rate).or(transaction.exchange_rate_scaled);
    let exchange_rate_on = quote.as_ref().map(|q| q.rate_on.clone()).or(transaction.exchange_rate_on.clone());
    update!(transaction {
        kind: &form.kind,
        description: &form.description,
        category: &category,
        element_key: form.element_key.as_deref(),
        amount_cents: base_amount,
        original_currency: original_currency.as_deref(),
        original_amount_cents,
        exchange_rate_scaled,
        exchange_rate_on: exchange_rate_on.as_deref(),
        occurred_on: &form.occurred_on
    })
    .await?;
    if let Some(quote) = &quote { currency_settings::save_equivalents(&transaction, quote).await?; }
    Ok(Json(json!({ "transaction": currency_settings::movement_json(&transaction, &house).await? })))
    }).await
}

pub async fn destroy(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let transaction = authorized_transaction(&auth, &request).await?;
    transaction.delete().await?;
    Ok(Json(json!({ "deleted": true })))
}

async fn authorized_transaction(user: &User, request: &Request) -> laravel::Result<Transaction> {
    let house: House = request.model("house").await?;
    houses::authorize(user, &house).await?;
    let id: u64 = request
        .route("transaction")
        .and_then(|id| id.parse().ok())
        .or_abort(404)?;
    let transaction = Transaction::query()
        .filter(Transaction::house_id.eq(house.id) & Transaction::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;
    if FinancingPayment::query()
        .filter(FinancingPayment::transaction_id.eq(id))
        .exists()
        .await?
    {
        laravel::validation::invalid!(transaction => "Gestiona este pago desde Financiamientos.");
    }
    if Debt::query().filter(Debt::transaction_id.eq(id)).exists().await?
        || DebtPayment::query()
            .filter(DebtPayment::transaction_id.eq(id))
            .exists()
            .await?
    {
        laravel::validation::invalid!(transaction => "Este movimiento está vinculado a una deuda. Gestiona su seguimiento en Deudas.");
    }
    if LoanPayment::query()
        .filter(LoanPayment::transaction_id.eq(id))
        .exists()
        .await?
    {
        laravel::validation::invalid!(transaction => "Edita o elimina este abono desde el historial de Préstamos realizados.");
    }
    if Loan::query().filter(Loan::transaction_id.eq(id)).exists().await?
        || LoanPayment::query()
            .filter(LoanPayment::transaction_id.eq(id))
            .exists()
            .await?
    {
        laravel::validation::invalid!(transaction => "Este movimiento está vinculado a un préstamo. Gestiona su seguimiento en Préstamos.");
    }
    Ok(transaction)
}

async fn validate(form: &TransactionInput) -> laravel::Result<String> {
    if form.kind != "income" && form.kind != "expense" {
        laravel::validation::invalid!(kind => "Selecciona ingreso o gasto.");
    }
    let category = match (form.category_key.as_deref(), form.element_key.as_deref()) {
        (Some(category_key), Some(element_key)) => {
            let Some((category, _)) = catalog::resolve(&form.kind, category_key, element_key).await? else {
                laravel::validation::invalid!(element_key => "El elemento no pertenece a la categoría y tipo seleccionados.");
            };
            category.name
        }
        (None, None) => {
            let Some(category) = form.category.as_deref().filter(|value| !value.trim().is_empty()) else {
                laravel::validation::invalid!(category => "Selecciona una categoría.");
            };
            if !Category::query()
                .filter(Category::kind.eq(&form.kind) & Category::name.eq(category))
                .exists()
                .await?
            {
                laravel::validation::invalid!(category => "Selecciona una categoría del nomenclador.");
            }
            category.to_string()
        }
        _ => laravel::validation::invalid!(element_key => "Selecciona una categoría y un elemento."),
    };
    if form.amount_cents <= 0 || form.amount_cents > 100_000_000_000 {
        laravel::validation::invalid!(amount_cents => "Introduce un importe válido.");
    }
    let d = form.occurred_on.as_bytes();
    if d.len() != 10
        || d[4] != b'-'
        || d[7] != b'-'
        || !d
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        laravel::validation::invalid!(occurred_on => "Usa una fecha con formato AAAA-MM-DD.");
    }
    let year: u32 = form.occurred_on[0..4].parse().unwrap_or(0);
    let month: usize = form.occurred_on[5..7].parse().unwrap_or(0);
    let day: u32 = form.occurred_on[8..10].parse().unwrap_or(0);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [
        0,
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if year == 0 || month == 0 || month > 12 || day == 0 || day > days[month] {
        laravel::validation::invalid!(occurred_on => "Introduce una fecha válida.");
    }
    Ok(category)
}
