use std::net::Ipv4Addr;

use laravel::config;
use laravel::config::Env;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;

#[config::section]
fn cors(env: &Env) -> Cors {
    let mut origins = vec![
        "http://localhost".to_owned(),
        "https://localhost".to_owned(),
        "capacitor://localhost".to_owned(),
        "http://localhost:5173".to_owned(),
        "http://127.0.0.1:5173".to_owned(),
    ];

    if let Some(app_url) = env.get::<String>("APP_URL")
        && let Some(authority) = local_http_authority(&app_url)
    {
        origins.push(format!("http://{authority}"));

        if let Some(host) = local_http_host(authority) {
            origins.push(format!("http://{host}"));
            origins.push(format!("http://{host}:5173"));
        }
    }

    if let Some(extra_origins) = env.get::<String>("CORS_ALLOWED_ORIGINS") {
        origins.extend(
            extra_origins
                .split(',')
                .map(str::trim)
                .filter(|origin| !origin.is_empty())
                .map(str::to_owned),
        );
    }

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: true,
    }
}

fn local_http_authority(url: &str) -> Option<&str> {
    let authority = url.strip_prefix("http://")?.split(['/', '?', '#']).next()?;
    local_http_host(authority).map(|_| authority)
}

fn local_http_host(authority: &str) -> Option<&str> {
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|byte| byte.is_ascii_digit()) => (host, Some(port)),
        Some(_) => return None,
        None => (authority, None),
    };

    if authority.contains('@') || port.is_some_and(|port| port.parse::<u16>().is_err()) {
        return None;
    }

    if host == "localhost" {
        return Some(host);
    }

    let ip = host.parse::<Ipv4Addr>().ok()?;
    let octets = ip.octets();
    let is_local = octets[0] == 10
        || octets[0] == 127
        || (octets[0] == 172 && (16..=31).contains(&octets[1]))
        || (octets[0] == 192 && octets[1] == 168);

    is_local.then_some(host)
}
