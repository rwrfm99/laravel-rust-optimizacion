use crate::http::handlers::houses;
use crate::models::{Category, House, PlanLine, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

const MONTHLY_LINE_LIMIT: u64 = 1_000;

#[laravel::input]
pub struct CopyInput {
    #[validate(required, min_length(7), max_length(7))]
    month: String,
}

impl ValidatesRequest for CopyInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn copy(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<CopyInput>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let bytes = form.month.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' || !bytes.iter().enumerate().all(|(i, b)| i == 4 || b.is_ascii_digit()) {
        laravel::validation::invalid!(month => "Introduce un mes válido.");
    }
    let year: u32 = form.month[..4].parse().unwrap_or(0);
    let month: u32 = form.month[5..].parse().unwrap_or(0);
    if year == 0 || !(1..=12).contains(&month) || (year == 1 && month == 1) {
        laravel::validation::invalid!(month => "Introduce un mes válido.");
    }
    let previous = if month == 1 {
        format!("{:04}-12", year - 1)
    } else {
        format!("{year:04}-{:02}", month - 1)
    };
    let house_id = house.id;
    let target = &form.month;
    db::transaction(async |_| {
        db::query!("SELECT id FROM houses WHERE id = {house_id} FOR UPDATE")
            .scalar::<i64>()
            .await?;
        let initialized =
            db::query!("SELECT COUNT(*) FROM plan_months WHERE house_id = {house_id} AND month = {target}")
                .scalar::<i64>()
                .await?
                .unwrap_or(0)
                > 0;
        if initialized {
            return Ok(Json(json!({"copied": 0})));
        }
        let exists = PlanLine::query()
            .filter(PlanLine::house_id.eq(house_id) & PlanLine::month.eq(target))
            .exists()
            .await?;
        let mut copied = 0;
        if !exists {
            let source = PlanLine::query()
                .filter(PlanLine::house_id.eq(house_id) & PlanLine::month.eq(&previous))
                .get()
                .await?;
            for line in source {
                create!(PlanLine {
                    house_id,
                    month: target,
                    group: &line.group,
                    category_key: line.category_key.as_deref(),
                    name: &line.name,
                    amount_cents: line.amount_cents
                })
                .await?;
                copied += 1;
            }
        }
        db::query!("INSERT INTO plan_months (house_id, month) VALUES ({house_id}, {target})")
            .statement()
            .await?;
        Ok(Json(json!({"copied": copied})))
    })
    .await
}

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
    db::transaction(async |_| {
        let house_id = house.id;
        db::query!("SELECT id FROM houses WHERE id = {house_id} FOR UPDATE")
            .scalar::<i64>()
            .await?;
        let category_key = resolve_category(&form, None, auth.id).await?;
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
        let month = &form.month;
        db::query!("INSERT INTO plan_months (house_id, month) VALUES ({house_id}, {month}) ON CONFLICT DO NOTHING")
            .statement()
            .await?;
        Ok(Json(json!({ "plan_line": line })))
    })
    .await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<PlanLineInput>) -> laravel::Result<Json<Value>> {
    let house: House = form.request().model("house").await?;
    houses::authorize(&auth, &house).await?;
    let initial: PlanLine = form.request().model("plan_line").await?;
    let house_id = house.id;
    let line_id = initial.id;
    db::transaction(async |_| {
        db::query!("SELECT id FROM houses WHERE id = {house_id} FOR UPDATE")
            .scalar::<i64>()
            .await?;
        let mut line = PlanLine::query()
            .filter(PlanLine::id.eq(line_id))
            .first()
            .await?
            .or_abort(404)?;
        if line.house_id != house.id {
            return Err(laravel::abort(404));
        }
        validate(&form)?;
        let old_month = &line.month;
        db::query!("INSERT INTO plan_months (house_id, month) VALUES ({house_id}, {old_month}) ON CONFLICT DO NOTHING")
            .statement()
            .await?;
        let new_month = &form.month;
        db::query!("INSERT INTO plan_months (house_id, month) VALUES ({house_id}, {new_month}) ON CONFLICT DO NOTHING")
            .statement()
            .await?;
        let category_key = resolve_category(&form, Some(&line), auth.id).await?;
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
    })
    .await
}

pub async fn destroy(auth: Authenticated<User>, house: House, plan_line: PlanLine) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    if plan_line.house_id != house.id {
        return Err(laravel::abort(404));
    }
    let house_id = house.id;
    let line_id = plan_line.id;
    db::transaction(async |_| {
        db::query!("SELECT id FROM houses WHERE id = {house_id} FOR UPDATE")
            .scalar::<i64>()
            .await?;
        let plan_line = PlanLine::query()
            .filter(PlanLine::id.eq(line_id) & PlanLine::house_id.eq(house_id))
            .first()
            .await?
            .or_abort(404)?;
        let month = &plan_line.month;
        db::query!("INSERT INTO plan_months (house_id, month) VALUES ({house_id}, {month}) ON CONFLICT DO NOTHING")
            .statement()
            .await?;
        plan_line.delete().await?;
        Ok(Json(json!({ "deleted": true })))
    })
    .await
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

async fn resolve_category(form: &PlanLineInput, current: Option<&PlanLine>, owner_user_id: u64) -> laravel::Result<Option<String>> {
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
    super::catalog::ensure_user_catalog(owner_user_id).await?;
    if !Category::query()
        .filter(Category::key.eq(key) & Category::kind.eq(kind) & Category::owner_user_id.eq(Some(owner_user_id)))
        .exists()
        .await? {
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
