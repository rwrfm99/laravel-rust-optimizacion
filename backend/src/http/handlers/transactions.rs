use crate::http::handlers::{catalog, houses};
use crate::models::{Category, House, Transaction, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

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
    Ok(Json(json!({ "transactions": transactions })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<TransactionInput>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let category = validate(&form).await?;
    let transaction = create!(Transaction {
        house_id: house.id,
        user_id: auth.id,
        kind: &form.kind,
        description: &form.description,
        category: &category,
        element_key: form.element_key.as_deref(),
        amount_cents: form.amount_cents,
        occurred_on: &form.occurred_on
    })
    .await?;
    Ok(Json(json!({ "transaction": transaction })))
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<TransactionInput>) -> laravel::Result<Json<Value>> {
    let mut transaction = authorized_transaction(&auth, form.request()).await?;
    let category = validate(&form).await?;
    update!(transaction {
        kind: &form.kind,
        description: &form.description,
        category: &category,
        element_key: form.element_key.as_deref(),
        amount_cents: form.amount_cents,
        occurred_on: &form.occurred_on
    })
    .await?;
    Ok(Json(json!({ "transaction": transaction })))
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
    Transaction::query()
        .filter(Transaction::house_id.eq(house.id) & Transaction::id.eq(id))
        .first()
        .await?
        .or_abort(404)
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
