use crate::http::handlers::houses;
use crate::models::{Category, House, PlanLine, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

const MONTHLY_LINE_LIMIT: u64 = 1_000;

#[laravel::input]
pub struct PlanLineInput {
    #[validate(required, min_length(7), max_length(7))]
    month: String,
    #[validate(required, max_length(20))]
    group: String,
    #[validate(max_length(60))]
    category_key: Sometimes<Option<String>>,
    #[validate(required, max_length(150))]
    name: String,
    amount_cents: i64,
}

impl ValidatesRequest for PlanLineInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let lines = PlanLine::query()
        .filter(PlanLine::house_id.eq(house.id))
        .order_by(PlanLine::month.desc())
        .order_by(PlanLine::id.asc())
        .get()
        .await?;
    Ok(Json(json!({ "plan_lines": lines })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<PlanLineInput>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    validate(&form)?;
    let category_key = resolve_category(&form, None).await?;
    ensure_room(house.id, &form.month).await?;
    let line = create!(PlanLine {
        house_id: house.id,
        month: &form.month,
        group: &form.group,
        category_key,
        name: form.name.trim(),
        amount_cents: form.amount_cents
    })
    .await?;
    Ok(Json(json!({ "plan_line": line })))
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<PlanLineInput>) -> laravel::Result<Json<Value>> {
    let house: House = form.request().model("house").await?;
    houses::authorize(&auth, &house).await?;
    let mut line: PlanLine = form.request().model("plan_line").await?;
    if line.house_id != house.id {
        return Err(laravel::abort(404));
    }
    validate(&form)?;
    let category_key = resolve_category(&form, Some(&line)).await?;
    if line.month != form.month {
        ensure_room(house.id, &form.month).await?;
    }
    update!(line {
        month: &form.month,
        group: &form.group,
        category_key,
        name: form.name.trim(),
        amount_cents: form.amount_cents
    })
    .await?;
    Ok(Json(json!({ "plan_line": line })))
}

pub async fn destroy(auth: Authenticated<User>, house: House, plan_line: PlanLine) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    if plan_line.house_id != house.id {
        return Err(laravel::abort(404));
    }
    plan_line.delete().await?;
    Ok(Json(json!({ "deleted": true })))
}

fn validate(form: &PlanLineInput) -> laravel::Result<()> {
    let d = form.month.as_bytes();
    if d.len() != 7
        || d[4] != b'-'
        || !d.iter().enumerate().all(|(i, c)| i == 4 || c.is_ascii_digit())
        || &form.month[0..4] == "0000"
        || !matches!(form.month[5..7].parse::<u8>(), Ok(1..=12))
    {
        laravel::validation::invalid!(month => "Introduce un mes válido.");
    }
    if !matches!(
        form.group.as_str(),
        "income" | "living" | "debt" | "remittance" | "other" | "savings"
    ) {
        laravel::validation::invalid!(group => "Selecciona un grupo válido.");
    }
    if form.name.trim().is_empty() {
        laravel::validation::invalid!(name => "Introduce un concepto.");
    }
    if !(0..=100_000_000_000).contains(&form.amount_cents) {
        laravel::validation::invalid!(amount_cents => "Introduce un importe válido.");
    }
    Ok(())
}

fn category_kind(group: &str) -> Option<&'static str> {
    match group {
        "income" => Some("income"),
        "savings" => None,
        _ => Some("expense"),
    }
}

async fn resolve_category(form: &PlanLineInput, current: Option<&PlanLine>) -> laravel::Result<Option<String>> {
    let kind = category_kind(&form.group);
    let key = match &form.category_key {
        Sometimes::Missing => {
            return Ok(current
                .filter(|line| category_kind(&line.group) == kind)
                .and_then(|line| line.category_key.clone()));
        }
        Sometimes::Present(None) => return Ok(None),
        Sometimes::Present(Some(key)) => key,
    };
    let Some(kind) = kind else {
        laravel::validation::invalid!(category_key => "La reserva de ahorro no lleva categoría.");
    };
    if !Category::query()
        .filter(Category::key.eq(key) & Category::kind.eq(kind))
        .exists()
        .await?
    {
        laravel::validation::invalid!(category_key => "Selecciona una categoría válida para este tipo de concepto.");
    }
    Ok(Some(key.clone()))
}

async fn ensure_room(house_id: u64, month: &str) -> laravel::Result<()> {
    let count = PlanLine::query()
        .filter(PlanLine::house_id.eq(house_id) & PlanLine::month.eq(month))
        .count()
        .await?;
    if count >= MONTHLY_LINE_LIMIT {
        laravel::validation::invalid!(month => "Se alcanzó el límite de conceptos para este mes.");
    }
    Ok(())
}
