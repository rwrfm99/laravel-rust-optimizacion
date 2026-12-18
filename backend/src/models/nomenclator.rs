use laravel::model::model;

#[model]
pub struct Category {
    pub id: u64,
    #[default]
    pub owner_user_id: Option<u64>,
    pub key: String,
    pub name: String,
    pub kind: String,
    pub icon: String,
}

#[model]
pub struct Element {
    pub id: u64,
    pub category_id: u64,
    pub key: String,
    pub name: String,
    pub icon: String,
}

#[model]
pub struct Country {
    pub id: u64,
    pub code: String,
    pub name: String,
    #[default]
    pub local_currency: Option<String>,
}

#[model]
pub struct Currency {
    pub id: u64,
    pub code: String,
    pub name: String,
}
