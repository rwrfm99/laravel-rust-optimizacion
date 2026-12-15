use laravel::db::{self, Transaction, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("categories", |table| {
        table.id();
        table.string("key").unique();
        table.string("name");
        table.string("kind");
        table.string("icon");
        table.unique(["name", "kind"]);
    }).await?;
    tx.schema().create("elements", |table| {
        table.id();
        table.foreign_id("category_id").constrained().restrict_on_delete();
        table.string("key");
        table.string("name");
        table.string("icon");
        table.unique(["category_id", "key"]);
    }).await?;
    tx.schema().create("countries", |table| {
        table.id();
        table.string("code").unique();
        table.string("name");
    }).await?;
    for category in CATEGORIES {
        let id = db::table("categories").insert_get_id(values! { key: category.key, name: category.name, kind: category.kind, icon: category.icon }, "id").await?;
        for element in category.elements {
            db::table("elements").insert(values! { category_id: id, key: element.key, name: element.name, icon: element.icon }).await?;
        }
    }
    let countries = [
        ("AD", "Andorra"),
        ("AE", "Emiratos Árabes Unidos"),
        ("AF", "Afganistán"),
        ("AG", "Antigua y Barbuda"),
        ("AI", "Anguila"),
        ("AL", "Albania"),
        ("AM", "Armenia"),
        ("AO", "Angola"),
        ("AQ", "Antártida"),
        ("AR", "Argentina"),
        ("AS", "Samoa Americana"),
        ("AT", "Austria"),
        ("AU", "Australia"),
        ("AW", "Aruba"),
        ("AX", "Islas Aland"),
        ("AZ", "Azerbaiyán"),
        ("BA", "Bosnia y Herzegovina"),
        ("BB", "Barbados"),
        ("BD", "Bangladés"),
        ("BE", "Bélgica"),
        ("BF", "Burkina Faso"),
        ("BG", "Bulgaria"),
        ("BH", "Baréin"),
        ("BI", "Burundi"),
        ("BJ", "Benín"),
        ("BL", "San Bartolomé"),
        ("BM", "Bermudas"),
        ("BN", "Brunéi"),
        ("BO", "Bolivia"),
        ("BQ", "Caribe neerlandés"),
        ("BR", "Brasil"),
        ("BS", "Bahamas"),
        ("BT", "Bután"),
        ("BV", "Isla Bouvet"),
        ("BW", "Botsuana"),
        ("BY", "Bielorrusia"),
        ("BZ", "Belice"),
        ("CA", "Canadá"),
        ("CC", "Islas Cocos"),
        ("CD", "República Democrática del Congo"),
        ("CF", "República Centroafricana"),
        ("CG", "Congo"),
        ("CH", "Suiza"),
        ("CI", "Côte d’Ivoire"),
        ("CK", "Islas Cook"),
        ("CL", "Chile"),
        ("CM", "Camerún"),
        ("CN", "China"),
        ("CO", "Colombia"),
        ("CR", "Costa Rica"),
        ("CU", "Cuba"),
        ("CV", "Cabo Verde"),
        ("CW", "Curazao"),
        ("CX", "Isla de Navidad"),
        ("CY", "Chipre"),
        ("CZ", "Chequia"),
        ("DE", "Alemania"),
        ("DJ", "Yibuti"),
        ("DK", "Dinamarca"),
        ("DM", "Dominica"),
        ("DO", "República Dominicana"),
        ("DZ", "Argelia"),
        ("EC", "Ecuador"),
        ("EE", "Estonia"),
        ("EG", "Egipto"),
        ("EH", "Sáhara Occidental"),
        ("ER", "Eritrea"),
        ("ES", "España"),
        ("ET", "Etiopía"),
        ("FI", "Finlandia"),
        ("FJ", "Fiyi"),
        ("FK", "Islas Malvinas"),
        ("FM", "Micronesia"),
        ("FO", "Islas Feroe"),
        ("FR", "Francia"),
        ("GA", "Gabón"),
        ("GB", "Reino Unido"),
        ("GD", "Granada"),
        ("GE", "Georgia"),
        ("GF", "Guayana Francesa"),
        ("GG", "Guernesey"),
        ("GH", "Ghana"),
        ("GI", "Gibraltar"),
        ("GL", "Groenlandia"),
        ("GM", "Gambia"),
        ("GN", "Guinea"),
        ("GP", "Guadalupe"),
        ("GQ", "Guinea Ecuatorial"),
        ("GR", "Grecia"),
        ("GS", "Islas Georgia del Sur y Sandwich del Sur"),
        ("GT", "Guatemala"),
        ("GU", "Guam"),
        ("GW", "Guinea-Bisáu"),
        ("GY", "Guyana"),
        ("HK", "RAE de Hong Kong (China)"),
        ("HM", "Islas Heard y McDonald"),
        ("HN", "Honduras"),
        ("HR", "Croacia"),
        ("HT", "Haití"),
        ("HU", "Hungría"),
        ("ID", "Indonesia"),
        ("IE", "Irlanda"),
        ("IL", "Israel"),
        ("IM", "Isla de Man"),
        ("IN", "India"),
        ("IO", "Territorio Británico del Océano Índico"),
        ("IQ", "Irak"),
        ("IR", "Irán"),
        ("IS", "Islandia"),
        ("IT", "Italia"),
        ("JE", "Jersey"),
        ("JM", "Jamaica"),
        ("JO", "Jordania"),
        ("JP", "Japón"),
        ("KE", "Kenia"),
        ("KG", "Kirguistán"),
        ("KH", "Camboya"),
        ("KI", "Kiribati"),
        ("KM", "Comoras"),
        ("KN", "San Cristóbal y Nieves"),
        ("KP", "Corea del Norte"),
        ("KR", "Corea del Sur"),
        ("KW", "Kuwait"),
        ("KY", "Islas Caimán"),
        ("KZ", "Kazajistán"),
        ("LA", "Laos"),
        ("LB", "Líbano"),
        ("LC", "Santa Lucía"),
        ("LI", "Liechtenstein"),
        ("LK", "Sri Lanka"),
        ("LR", "Liberia"),
        ("LS", "Lesoto"),
        ("LT", "Lituania"),
        ("LU", "Luxemburgo"),
        ("LV", "Letonia"),
        ("LY", "Libia"),
        ("MA", "Marruecos"),
        ("MC", "Mónaco"),
        ("MD", "Moldavia"),
        ("ME", "Montenegro"),
        ("MF", "San Martín"),
        ("MG", "Madagascar"),
        ("MH", "Islas Marshall"),
        ("MK", "Macedonia del Norte"),
        ("ML", "Mali"),
        ("MM", "Myanmar (Birmania)"),
        ("MN", "Mongolia"),
        ("MO", "RAE de Macao (China)"),
        ("MP", "Islas Marianas del Norte"),
        ("MQ", "Martinica"),
        ("MR", "Mauritania"),
        ("MS", "Montserrat"),
        ("MT", "Malta"),
        ("MU", "Mauricio"),
        ("MV", "Maldivas"),
        ("MW", "Malaui"),
        ("MX", "México"),
        ("MY", "Malasia"),
        ("MZ", "Mozambique"),
        ("NA", "Namibia"),
        ("NC", "Nueva Caledonia"),
        ("NE", "Níger"),
        ("NF", "Isla Norfolk"),
        ("NG", "Nigeria"),
        ("NI", "Nicaragua"),
        ("NL", "Países Bajos"),
        ("NO", "Noruega"),
        ("NP", "Nepal"),
        ("NR", "Nauru"),
        ("NU", "Niue"),
        ("NZ", "Nueva Zelanda"),
        ("OM", "Omán"),
        ("PA", "Panamá"),
        ("PE", "Perú"),
        ("PF", "Polinesia Francesa"),
        ("PG", "Papúa Nueva Guinea"),
        ("PH", "Filipinas"),
        ("PK", "Pakistán"),
        ("PL", "Polonia"),
        ("PM", "San Pedro y Miquelón"),
        ("PN", "Islas Pitcairn"),
        ("PR", "Puerto Rico"),
        ("PS", "Territorios Palestinos"),
        ("PT", "Portugal"),
        ("PW", "Palaos"),
        ("PY", "Paraguay"),
        ("QA", "Catar"),
        ("RE", "Reunión"),
        ("RO", "Rumanía"),
        ("RS", "Serbia"),
        ("RU", "Rusia"),
        ("RW", "Ruanda"),
        ("SA", "Arabia Saudí"),
        ("SB", "Islas Salomón"),
        ("SC", "Seychelles"),
        ("SD", "Sudán"),
        ("SE", "Suecia"),
        ("SG", "Singapur"),
        ("SH", "Santa Elena"),
        ("SI", "Eslovenia"),
        ("SJ", "Svalbard y Jan Mayen"),
        ("SK", "Eslovaquia"),
        ("SL", "Sierra Leona"),
        ("SM", "San Marino"),
        ("SN", "Senegal"),
        ("SO", "Somalia"),
        ("SR", "Surinam"),
        ("SS", "Sudán del Sur"),
        ("ST", "Santo Tomé y Príncipe"),
        ("SV", "El Salvador"),
        ("SX", "Sint Maarten"),
        ("SY", "Siria"),
        ("SZ", "Esuatini"),
        ("TC", "Islas Turcas y Caicos"),
        ("TD", "Chad"),
        ("TF", "Territorios Australes Franceses"),
        ("TG", "Togo"),
        ("TH", "Tailandia"),
        ("TJ", "Tayikistán"),
        ("TK", "Tokelau"),
        ("TL", "Timor-Leste"),
        ("TM", "Turkmenistán"),
        ("TN", "Túnez"),
        ("TO", "Tonga"),
        ("TR", "Turquía"),
        ("TT", "Trinidad y Tobago"),
        ("TV", "Tuvalu"),
        ("TW", "Taiwán"),
        ("TZ", "Tanzania"),
        ("UA", "Ucrania"),
        ("UG", "Uganda"),
        ("UM", "Islas menores alejadas de EE. UU."),
        ("US", "Estados Unidos"),
        ("UY", "Uruguay"),
        ("UZ", "Uzbekistán"),
        ("VA", "Ciudad del Vaticano"),
        ("VC", "San Vicente y las Granadinas"),
        ("VE", "Venezuela"),
        ("VG", "Islas Vírgenes Británicas"),
        ("VI", "Islas Vírgenes de EE. UU."),
        ("VN", "Vietnam"),
        ("VU", "Vanuatu"),
        ("WF", "Wallis y Futuna"),
        ("WS", "Samoa"),
        ("YE", "Yemen"),
        ("YT", "Mayotte"),
        ("ZA", "Sudáfrica"),
        ("ZM", "Zambia"),
        ("ZW", "Zimbabue"),
    ];
    for (code, name) in countries {
        db::table("countries").insert(values! { code: code, name: name }).await?;
    }
    Ok(())
}

pub struct Category {
    pub key: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub icon: &'static str,
    pub elements: &'static [Element],
}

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

