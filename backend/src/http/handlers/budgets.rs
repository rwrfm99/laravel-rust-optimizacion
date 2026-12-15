use crate::http::handlers::houses;
use crate::models::{Budget, Category, House, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::{Value, json};

#[laravel::input]
pub struct BudgetInput {
    #[validate(required, max_length(80))]
    category: String,
    #[validate(required, min_length(7), max_length(7))]
    month: String,
    amount_cents: i64,
}

impl ValidatesRequest for BudgetInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let budgets = Budget::query()
        .filter(Budget::house_id.eq(house.id))
        .order_by(Budget::month.desc())
        .order_by(Budget::id.desc())
        .get()
        .await?;
    Ok(Json(json!({ "budgets": budgets })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<BudgetInput>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    if !Category::query()
        .filter(Category::kind.eq("expense") & Category::name.eq(&form.category))
        .exists()
        .await?
    {
        laravel::validation::invalid!(category => "Selecciona una categoría de gastos del nomenclador.");
    }
    let d = form.month.as_bytes();
    if d.len() != 7
        || d[4] != b'-'
        || !d.iter().enumerate().all(|(i, c)| i == 4 || c.is_ascii_digit())
        || &form.month[0..4] == "0000"
        || !matches!(form.month[5..7].parse::<u8>(), Ok(1..=12))
    {
        laravel::validation::invalid!(month => "Introduce un mes válido.");
    }
    if form.amount_cents <= 0 || form.amount_cents > 100_000_000_000 {
        laravel::validation::invalid!(amount_cents => "Introduce un importe válido.");
    }
    let existing = Budget::query()
        .filter(Budget::house_id.eq(house.id) & Budget::month.eq(&form.month) & Budget::category.eq(&form.category))
        .first()
        .await?;
    let budget = if let Some(mut budget) = existing {
        update!(budget {
            amount_cents: form.amount_cents
        })
        .await?;
        budget
    } else {
        create!(Budget {
            house_id: house.id,
            category: &form.category,
            month: &form.month,
            amount_cents: form.amount_cents
        })
        .await?
    };
    Ok(Json(json!({ "budget": budget })))
}
