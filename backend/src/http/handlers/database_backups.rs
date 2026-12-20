use crate::models::{User, UserPolicy};
use laravel::auth::{Authenticated, Authorizable};
use laravel::config::database::{Database, Source};
use laravel::http::Download;
use std::io::Read;
use std::process::{Command, Stdio};

const MAX_BACKUP_BYTES: u64 = 256 * 1024 * 1024;

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Download> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let config = laravel::config();
    let database = config.section::<Database>();
    let connection = database.connections.get(&database.default).ok_or_else(|| laravel::abort(503))?;
    // Explicit write-host configurations require a separate resolution policy.
    if connection.write.is_some() { return Err(laravel::abort(503)); }
    let Source::Url(url) = &connection.source else { return Err(laravel::abort(503)); };
    if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) { return Err(laravel::abort(503)); }
    let url = url.clone();
    let bytes = tokio::task::spawn_blocking(move || dump(&url)).await.map_err(|_| laravel::abort(500))?.map_err(|_| laravel::abort(503))?;
    Ok(Download::new("salva-postgresql.dump", bytes).with_header("cache-control", "no-store"))
}

fn dump(url: &str) -> std::io::Result<Vec<u8>> {
    let connection = connection_environment(url)?;
    let program = std::env::var_os("BACKUP_PG_DUMP").unwrap_or_else(|| {
        #[cfg(windows)]
        if let Some(base) = std::env::var_os("ProgramFiles") {
            let path = std::path::PathBuf::from(base).join("PostgreSQL").join("17").join("bin").join("pg_dump.exe");
            if path.is_file() { return path.into_os_string(); }
        }
        "pg_dump".into()
    });
    let mut command = Command::new(program);
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().to_ascii_uppercase().starts_with("PG") { command.env_remove(key); }
    }
    command.args(["--format=custom", "--no-owner", "--no-acl", "--no-password"]).env("PGCONNECT_TIMEOUT", "10");
    for (key, value) in connection { command.env(key, value); }
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let mut bytes = Vec::new();
    let read = child.stdout.take().unwrap().take(MAX_BACKUP_BYTES + 1).read_to_end(&mut bytes);
    if read.is_err() || bytes.len() as u64 > MAX_BACKUP_BYTES {
        let _ = child.kill();
        let _ = child.wait();
        return Err(std::io::Error::other("backup failed or exceeded limit"));
    }
    if !child.wait()?.success() { return Err(std::io::Error::other("backup failed")); }
    Ok(bytes)
}

pub(crate) fn connection_environment(value: &str) -> std::io::Result<Vec<(&'static str, String)>> {
    let invalid = || std::io::Error::new(std::io::ErrorKind::InvalidInput, "unsupported database connection");
    let url = url::Url::parse(value).map_err(|_| invalid())?;
    if !matches!(url.scheme(), "postgres" | "postgresql") { return Err(invalid()); }
    let decode = |s: &str| percent_encoding::percent_decode_str(s).decode_utf8().map(|s| s.into_owned()).map_err(|_| invalid());
    let database = url.path().strip_prefix('/').filter(|s| !s.is_empty()).ok_or_else(invalid)?;
    let mut env = vec![("PGDATABASE", decode(database)?)];
    let host = url.host_str().filter(|host| !host.contains(',')).ok_or_else(invalid)?;
    env.push(("PGHOST", host.to_owned()));
    if let Some(port) = url.port() { env.push(("PGPORT", port.to_string())); }
    if !url.username().is_empty() { env.push(("PGUSER", decode(url.username())?)); }
    if let Some(password) = url.password() { env.push(("PGPASSWORD", decode(password)?)); }
    for (key, value) in url.query_pairs() {
        let name = match key.as_ref() {
            "sslmode" => "PGSSLMODE", "sslrootcert" => "PGSSLROOTCERT", "sslcert" => "PGSSLCERT", "sslkey" => "PGSSLKEY",
            "application_name" => "PGAPPNAME", "connect_timeout" => "PGCONNECT_TIMEOUT", "options" => "PGOPTIONS",
            _ => return Err(invalid()),
        };
        env.push((name, value.into_owned()));
    }
    Ok(env)
}

#[cfg(test)]
mod tests {
    use super::connection_environment;

    #[test]
    fn separates_uri_credentials_and_connection_options() {
        let env = connection_environment("postgresql://user%40name:p%40ss@localhost:5433/my%20db?sslmode=require").unwrap();
        for expected in [("PGHOST", "localhost"), ("PGPORT", "5433"), ("PGUSER", "user@name"), ("PGPASSWORD", "p@ss"), ("PGDATABASE", "my db"), ("PGSSLMODE", "require")] {
            assert!(env.iter().any(|(key, value)| *key == expected.0 && value == expected.1));
        }
        assert!(connection_environment("postgres://localhost/db?unknown=1").is_err());
    }
}
