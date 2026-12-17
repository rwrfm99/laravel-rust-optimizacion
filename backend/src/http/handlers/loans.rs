use crate::http::handlers::{catalog, houses};
use crate::models::{Category, House, Loan, LoanPayment, Transaction, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

// ── store input (creates transaction + loan together) ─────────────────────────

#[laravel::input]
pub struct LoanStoreInput {
    // transaction fields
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
    #[validate(required, date, today_or_before)]
    occurred_on: String,
    // loan fields
    #[validate(required, max_length(150))]
    borrower: String,
    #[validate(date)]
    due_on: Option<String>,
    #[validate(max_length(500))]
    notes: Option<String>,
}

impl ValidatesRequest for LoanStoreInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

// ── update input (edits loan metadata only) ───────────────────────────────────

#[laravel::input]
pub struct LoanUpdateInput {
    #[validate(required, max_length(150))]
    borrower: String,
    #[validate(date)]
    due_on: Option<String>,
    #[validate(max_length(500))]
    notes: Option<String>,
}

impl ValidatesRequest for LoanUpdateInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

// ── handlers ──────────────────────────────────────────────────────────────────

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let loans = Loan::query()
        .filter(Loan::house_id.eq(house.id))
        .order_by(Loan::occurred_on.desc())
        .order_by(Loan::id.desc())
        .get()
        .await?;
    let mut result = Vec::with_capacity(loans.len());
    for loan in loans {
        let payments = LoanPayment::query()
            .filter(LoanPayment::loan_id.eq(loan.id))
            .order_by(LoanPayment::paid_on.asc())
            .order_by(LoanPayment::id.asc())
            .get()
            .await?;
        let paid_cents: i64 = payments.iter().map(|p| p.amount_cents).sum();
        let remaining_cents = (loan.amount_cents - paid_cents).max(0);
        result.push(json!({
            "id": loan.id,
            "borrower": loan.borrower,
            "due_on": loan.due_on,
            "notes": loan.notes,
            "amount_cents": loan.amount_cents,
            "currency": loan.currency,
            "occurred_on": loan.occurred_on,
            "paid_cents": paid_cents,
            "remaining_cents": remaining_cents,
            "payments": payments,
        }));
    }
    Ok(Json(json!({ "loans": result })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<LoanStoreInput>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    validate_transaction(&form).await?;
    validate_dates(&form.occurred_on, form.due_on.as_deref())?;

    let borrower = form.borrower.trim();
    if borrower.is_empty() {
        laravel::validation::invalid!(borrower => "Introduce el nombre de la persona.");
    }

    let category = resolve_category(&form).await?;
    db::transaction(async |_| {
        let transaction = create!(Transaction {
            house_id: house.id,
            user_id: auth.id,
            kind: &form.kind,
            description: &form.description,
            category: &category,
            element_key: form.element_key.as_deref(),
            amount_cents: form.amount_cents,
            occurred_on: &form.occurred_on,
        })
        .await?;

        let transaction = super::currency_settings::capture_base(transaction).await?;

        let loan = create!(Loan {
            house_id: house.id,
            transaction_id: transaction.id,
            borrower,
            due_on: form.due_on.as_deref(),
            notes: form.notes.as_deref(),
            amount_cents: form.amount_cents,
            currency: &house.currency,
            occurred_on: &form.occurred_on,
        })
        .await?;

        Ok(Json(
            json!({ "transaction": linked_transaction(&transaction, loan.id), "loan": loan }),
        ))
    })
    .await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<LoanUpdateInput>) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let mut loan = lock_loan(&auth, form.request()).await?;
        validate_dates(&loan.occurred_on, form.due_on.as_deref())?;
        let borrower = form.borrower.trim();
        if borrower.is_empty() {
            laravel::validation::invalid!(borrower => "Introduce el nombre de la persona.");
        }
        update!(loan {
            borrower,
            due_on: form.due_on.as_deref(),
            notes: form.notes.as_deref(),
        })
        .await?;
        Ok(Json(json!({ "loan": loan })))
    })
    .await
}

pub async fn destroy(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let loan = lock_loan(&auth, &request).await?;
        LoanPayment::query()
            .filter(LoanPayment::loan_id.eq(loan.id))
            .delete()
            .await?;
        loan.delete().await?;
        Ok(Json(json!({ "deleted": true })))
    })
    .await
}

pub async fn lock_loan(user: &User, request: &Request) -> laravel::Result<Loan> {
    let house: House = request.model("house").await?;
    houses::authorize(user, &house).await?;
    let house_id = house.id;
    let id: u64 = request.route("loan").and_then(|id| id.parse().ok()).or_abort(404)?;
    db::query!("SELECT * FROM loans WHERE house_id = {house_id} AND id = {id} FOR UPDATE")
        .select_one_as::<Loan>()
        .await?
        .or_abort(404)
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn validate_dates(occurred_on: &str, due_on: Option<&str>) -> laravel::Result<()> {
    if occurred_on.starts_with("0000") {
        laravel::validation::invalid!(occurred_on => "Introduce una fecha válida.");
    }
    if due_on.is_some_and(|date| date < occurred_on) {
        laravel::validation::invalid!(due_on => "El vencimiento no puede ser anterior al préstamo.");
    }
    Ok(())
}

pub fn linked_transaction(transaction: &Transaction, loan_id: u64) -> Value {
    let mut value = json!(transaction);
    value["loan_id"] = json!(loan_id);
    value
}

async fn validate_transaction(form: &LoanStoreInput) -> laravel::Result<()> {
    if form.kind != "expense" {
        laravel::validation::invalid!(kind => "Un préstamo debe registrarse como gasto.");
    }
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
        laravel::validation::invalid!(occurred_on => "Usa el formato AAAA-MM-DD.");
    }
    Ok(())
}

async fn resolve_category(form: &LoanStoreInput) -> laravel::Result<String> {
    match (form.category_key.as_deref(), form.element_key.as_deref()) {
        (Some(category_key), Some(element_key)) => {
            let Some((category, _)) = catalog::resolve(&form.kind, category_key, element_key).await? else {
                laravel::validation::invalid!(element_key => "El elemento no pertenece a la categoría seleccionada.");
            };
            Ok(category.name)
        }
        (None, None) => {
            let Some(category) = form.category.as_deref().filter(|v| !v.trim().is_empty()) else {
                laravel::validation::invalid!(category => "Selecciona una categoría.");
            };
            if !Category::query()
                .filter(Category::kind.eq(&form.kind) & Category::name.eq(category))
                .exists()
                .await?
            {
                laravel::validation::invalid!(category => "Selecciona una categoría del nomenclador.");
            }
            Ok(category.to_string())
        }
        _ => laravel::validation::invalid!(element_key => "Selecciona una categoría y un elemento."),
    }
}
