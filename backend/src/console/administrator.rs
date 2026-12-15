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
        .password("Contraseña (mínimo 12 caracteres)")
        .required(true)
        .validate(|value: &String| {
            if value.len() >= 12 && value.len() <= 72 {
                Ok(())
            } else {
                Err("Usa entre 12 y 72 caracteres.")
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
