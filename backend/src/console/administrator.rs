use crate::models::{Role, User};
use laravel::console::{Console, command};
use laravel::model::create;

/// Create the initial administrator interactively.
#[command("admin:create")]
pub async fn create_administrator(console: &mut Console) -> laravel::Result<()> {
    if User::query().filter(User::role.eq("admin")).exists().await? {
        console.error("Ya existe un administrador. Usa el panel para crear otros usuarios.");
        return Ok(());
    }
    let name = console.ask("Nombre").required(true).await?;
    let email = console
        .ask("Correo electrónico")
        .required(true)
        .await?
        .trim()
        .to_lowercase();
    let password = console
        .password("Contraseña (mínimo 6 caracteres, con mayúscula, minúscula, número y símbolo)")
        .required(true)
        .validate(|value: &String| {
            let has_uppercase = value.chars().any(char::is_uppercase);
            let has_lowercase = value.chars().any(char::is_lowercase);
            let has_number = value.chars().any(char::is_numeric);
            let has_symbol = value.chars().any(|character| !character.is_alphanumeric());
            if value.chars().count() >= 6 && has_uppercase && has_lowercase && has_number && has_symbol {
                Ok(())
            } else {
                Err("Usa al menos 6 caracteres e incluye mayúscula, minúscula, número y símbolo.")
            }
        })
        .await?;
    for name in ["admin", "usuario"] {
        if !Role::query().filter(Role::name.eq(name)).exists().await? {
            create!(Role { name: name }).await?;
        }
    }
    create!(User {
        name: &name,
        email: &email,
        password: &password,
        role: "admin"
    })
    .await?;
    console.success("Administrador creado.");
    Ok(())
}
