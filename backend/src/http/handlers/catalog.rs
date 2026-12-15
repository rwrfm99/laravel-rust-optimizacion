use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::User;

#[derive(Serialize)]
pub struct Category {
    pub key: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub icon: &'static str,
    pub elements: &'static [Element],
}

#[derive(Serialize)]
pub struct Element {
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
}

macro_rules! category {
    ($key:literal, $name:literal, $kind:literal, $icon:literal; $(($item_key:literal, $item_name:literal, $item_icon:literal)),+ $(,)?) => {
        Category { key: $key, name: $name, kind: $kind, icon: $icon, elements: &[
            $(Element { key: $item_key, name: $item_name, icon: $item_icon }),+
        ] }
    };
}

pub static CATEGORIES: &[Category] = &[
    category!("housing", "Vivienda", "expense", "home";
        ("rent", "Alquiler", "key"), ("mortgage", "Hipoteca", "account_balance"),
        ("maintenance", "Mantenimiento", "handyman"), ("condominium", "Condominio", "apartment")),
    category!("utilities", "Servicios del hogar", "expense", "electrical_services";
        ("electricity", "Electricidad", "bolt"), ("water", "Agua", "water_drop"),
        ("gas", "Gas", "local_fire_department"), ("internet", "Internet", "wifi"),
        ("phone", "Telefonía", "phone_iphone")),
    category!("food", "Alimentación", "expense", "restaurant";
        ("groceries", "Supermercado", "shopping_cart"), ("restaurants", "Restaurantes", "restaurant"),
        ("drinking_water", "Agua potable", "local_drink")),
    category!("transport", "Transporte", "expense", "directions_car";
        ("public_transport", "Transporte público", "directions_bus"), ("fuel", "Combustible", "local_gas_station"),
        ("vehicle_maintenance", "Mantenimiento del vehículo", "car_repair"), ("taxi", "Taxi y aplicaciones", "local_taxi")),
    category!("health", "Salud", "expense", "health_and_safety";
        ("medical_care", "Consultas médicas", "medical_services"), ("medicines", "Medicamentos", "medication"),
        ("insurance_health", "Seguro médico", "health_and_safety")),
    category!("education", "Educación", "expense", "school";
        ("tuition", "Matrícula y estudios", "school"), ("supplies", "Útiles y materiales", "menu_book"),
        ("courses", "Cursos", "cast_for_education")),
    category!("family", "Familia y cuidado", "expense", "family_restroom";
        ("childcare", "Cuidado infantil", "child_care"), ("eldercare", "Cuidado de familiares", "elderly"),
        ("pets", "Mascotas", "pets")),
    category!("personal", "Gastos personales", "expense", "person";
        ("clothing", "Ropa y calzado", "checkroom"), ("personal_care", "Cuidado personal", "face")),
    category!("leisure", "Ocio y suscripciones", "expense", "sports_esports";
        ("entertainment", "Entretenimiento", "movie"), ("subscriptions", "Suscripciones", "subscriptions"),
        ("travel", "Viajes", "flight")),
    category!("financial_expense", "Finanzas y obligaciones", "expense", "account_balance";
        ("debt_payment", "Pago de deudas", "credit_card"), ("taxes", "Impuestos", "receipt_long"),
        ("fees", "Comisiones", "payments")),
    category!("other_expense", "Otros gastos", "expense", "more_horiz";
        ("other_expense_item", "Otros gastos", "more_horiz")),
    category!("employment", "Trabajo", "income", "work";
        ("salary", "Salario", "payments"), ("bonus", "Bonificación", "workspace_premium"),
        ("freelance", "Trabajo independiente", "laptop_mac")),
    category!("business_income", "Negocio", "income", "storefront";
        ("sales", "Ventas", "point_of_sale"), ("services_income", "Servicios", "handshake")),
    category!("financial_income", "Rendimientos", "income", "trending_up";
        ("interest", "Intereses", "savings"), ("dividends", "Dividendos", "trending_up"),
        ("rental_income", "Alquiler cobrado", "real_estate_agent")),
    category!("support_income", "Apoyo y beneficios", "income", "volunteer_activism";
        ("benefits", "Beneficios", "redeem"), ("family_support", "Apoyo familiar", "family_restroom"),
        ("pension", "Pensión", "elderly")),
    category!("other_income", "Otros ingresos", "income", "more_horiz";
        ("refund", "Reembolso", "currency_exchange"), ("gift", "Regalo", "card_giftcard"),
        ("other_income_item", "Otros ingresos", "more_horiz")),
];

pub async fn index(_auth: Authenticated<User>) -> Json<Value> {
    Json(json!({ "categories": CATEGORIES }))
}

pub fn resolve(kind: &str, category_key: &str, element_key: &str) -> Option<(&'static Category, &'static Element)> {
    let category = CATEGORIES
        .iter()
        .find(|category| category.kind == kind && category.key == category_key)?;
    let element = category.elements.iter().find(|element| element.key == element_key)?;
    Some((category, element))
}
