use crate::http::handlers::database_backups::connection_environment;
use crate::models::{User, UserPolicy};
use laravel::auth::{Authenticated, Authorizable};
use laravel::config::database::{Database, Source};
use laravel::http::Request;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static RESTORING: AtomicBool = AtomicBool::new(false);
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

pub async fn store(auth: Authenticated<User>, request: Request) -> laravel::Result<&'static str> {
    auth.authorize(UserPolicy::administer, ()).await?;
    if std::env::var("BACKUP_RESTORE_DEDICATED_DATABASE").as_deref() != Ok("true") { return Err(laravel::abort(503)); }
    let bytes = request.content().ok_or_else(|| laravel::abort(400))?.to_vec();
    if !bytes.starts_with(b"PGDMP") { return Err(laravel::abort(400)); }
    let config = laravel::config();
    let database = config.section::<Database>();
    let connection = database.connections.get(&database.default).ok_or_else(|| laravel::abort(503))?;
    if connection.write.is_some() { return Err(laravel::abort(503)); }
    let Source::Url(url) = &connection.source else { return Err(laravel::abort(503)); };
    let url = url.clone();
    if RESTORING.swap(true, Ordering::AcqRel) { return Err(laravel::abort(409)); }
    let result = tokio::task::spawn_blocking(move || {
        struct Guard;
        impl Drop for Guard { fn drop(&mut self) { RESTORING.store(false, Ordering::Release); } }
        let _guard = Guard;
        restore(&url, &bytes)
    }).await.map_err(|_| laravel::abort(500))?;
    result.map_err(|_| laravel::abort(503))?;
    Ok("Restauración completada")
}

fn restore(url: &str, bytes: &[u8]) -> std::io::Result<()> {
    let env = connection_environment(url)?;
    let path = std::env::temp_dir().join(format!("restore-{}-{}.dump", std::process::id(), NEXT_FILE.fetch_add(1, Ordering::Relaxed)));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path)?;
    struct Remove(std::path::PathBuf);
    impl Drop for Remove { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let _remove = Remove(path.clone());
    file.write_all(bytes)?;
    drop(file);
    let program = |key: &str, default: &str| std::env::var_os(key).unwrap_or_else(|| {
        #[cfg(windows)]
        if let Some(base) = std::env::var_os("ProgramFiles") {
            let path = std::path::PathBuf::from(base).join("PostgreSQL").join("17").join("bin").join(format!("{default}.exe"));
            if path.is_file() { return path.into_os_string(); }
        }
        default.into()
    });
    let mut psql = Command::new(program("BACKUP_PSQL", "psql"));
    for (key, _) in std::env::vars_os() { if key.to_string_lossy().to_ascii_uppercase().starts_with("PG") { psql.env_remove(key); } }
    for (key, value) in env { psql.env(key, value); }
    let mut db = psql.args(["--no-psqlrc", "--no-password", "--quiet", "--tuples-only", "--no-align", "--set", "ON_ERROR_STOP=1"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let mut output = db.stdout.take().ok_or_else(|| std::io::Error::other("missing stdout"))?;
    let reader = std::thread::spawn(move || {
        let mut tail = Vec::new();
        let mut buffer = [0u8; 4096];
        while let Ok(n) = output.read(&mut buffer) {
            if n == 0 { break; }
            tail.extend_from_slice(&buffer[..n]);
            if tail.len() > 4096 { tail.drain(..tail.len() - 4096); }
        }
        tail
    });
    let mut input = db.stdin.take().ok_or_else(|| std::io::Error::other("missing stdin"))?;
    let result = (|| -> std::io::Result<()> {
        input.write_all(b"BEGIN;\nDO $$ DECLARE s record; BEGIN IF NOT pg_try_advisory_xact_lock(783627205, 1) THEN RAISE EXCEPTION 'restore already running'; END IF; FOR s IN SELECT nspname FROM pg_namespace WHERE nspname NOT LIKE 'pg\\_%' ESCAPE '\\' AND nspname <> 'information_schema' LOOP EXECUTE format('DROP SCHEMA %I CASCADE', s.nspname); END LOOP; FOR s IN SELECT oid FROM pg_largeobject_metadata LOOP PERFORM lo_unlink(s.oid); END LOOP; END $$;\nCREATE SCHEMA public;\n")?;
        let mut restore = Command::new(program("BACKUP_PG_RESTORE", "pg_restore"))
            .args(["--no-owner", "--no-acl", "--file", "-"]).arg(&path).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let copy = std::io::copy(&mut restore.stdout.take().unwrap(), &mut input);
        let status = restore.wait()?;
        copy?;
        if !status.success() { return Err(std::io::Error::other("invalid archive")); }
        input.write_all(b"\nCOMMIT;\n\\echo CODEX_RESTORE_COMMITTED\n")?;
        Ok(())
    })();
    drop(input);
    let status = db.wait()?;
    let output = reader.join().map_err(|_| std::io::Error::other("restore output failed"))?;
    result?;
    if !status.success() || !String::from_utf8_lossy(&output).trim_end().ends_with("CODEX_RESTORE_COMMITTED") { return Err(std::io::Error::other("restore failed")); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires an isolated PostgreSQL database"]
    fn restores_and_rolls_back_on_invalid_archive() {
        let url = std::env::var("RESTORE_TEST_DATABASE_URL").expect("isolated test database URL required");
        let run_sql = |sql: &str| {
            let result = Command::new(std::env::var_os("BACKUP_PSQL").unwrap())
                .args(["-X", "-qAt", "-v", "ON_ERROR_STOP=1", "-d", &url, "-c", sql])
                .output().unwrap();
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
            String::from_utf8_lossy(&result.stdout).trim().to_owned()
        };
        run_sql("DROP TABLE IF EXISTS restore_probe, extra_probe; CREATE TABLE restore_probe (value text); INSERT INTO restore_probe VALUES ('saved');");
        let dump = Command::new(std::env::var_os("BACKUP_PG_DUMP").unwrap())
            .args(["--format=custom", "--no-owner", "--no-acl", "--dbname", &url]).output().unwrap();
        assert!(dump.status.success(), "{}", String::from_utf8_lossy(&dump.stderr));
        run_sql("UPDATE restore_probe SET value = 'changed'; CREATE TABLE extra_probe (value text);");
        restore(&url, &dump.stdout).unwrap();
        assert_eq!(run_sql("SELECT value FROM restore_probe"), "saved");
        assert_eq!(run_sql("SELECT to_regclass('public.extra_probe') IS NULL"), "t");
        run_sql("UPDATE restore_probe SET value = 'survives';");
        let truncated = &dump.stdout[..dump.stdout.len() / 2];
        assert!(restore(&url, truncated).is_err());
        assert_eq!(run_sql("SELECT value FROM restore_probe"), "survives");
    }
}
