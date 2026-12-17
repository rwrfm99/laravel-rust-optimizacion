use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct ElToque {
    #[env("ELTOQUE_API_KEY")]
    pub api_key: Option<String>,
}
