use crate::http::handlers::houses;
use crate::models::{House, HouseInvitation, HouseMembership, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct InvitationInput {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize_owner(&auth, &house).await?;
    let house_id = house.id;
    let mut rows = db::query!("SELECT hm.id, hm.user_id, u.name, u.email FROM house_memberships hm JOIN users u ON u.id=hm.user_id WHERE hm.house_id={house_id} ORDER BY u.name")
        .select_as::<Value>().await?;
    for item in &mut rows {
        let owner = item.get("user_id").and_then(Value::as_u64) == house.owner_user_id;
        item["owner"] = json!(owner);
    }
    let pending = HouseInvitation::query()
        .filter(HouseInvitation::house_id.eq(house.id) & HouseInvitation::status.eq("pending") & HouseInvitation::expires_at.gt(laravel::now().timestamp()))
        .order_by(HouseInvitation::created_at.desc())
        .get().await?;
    let mut invitations = Vec::with_capacity(pending.len());
    for invitation in pending {
        let invitee = User::find_or_fail(invitation.invitee_user_id).await?;
        invitations.push(json!({"id": invitation.id, "email": invitee.email, "expires_at": invitation.expires_at}));
    }
    Ok(Json(json!({"memberships": rows, "invitations": invitations})))
}

pub async fn store(auth: Authenticated<User>, house: House, Valid(form): Valid<InvitationInput>) -> laravel::Result<Json<Value>> {
    houses::authorize_owner(&auth, &house).await?;
    let Some(invitee) = User::query().filter(User::email.eq(&form.email)).first().await? else {
        laravel::validation::invalid!(email => "No existe una cuenta registrada con ese correo.");
    };
    if invitee.id == auth.id || HouseMembership::query().filter(HouseMembership::house_id.eq(house.id) & HouseMembership::user_id.eq(invitee.id)).exists().await? {
        laravel::validation::invalid!(email => "Esta cuenta ya tiene acceso a la casa.");
    }
    if HouseInvitation::query().filter(HouseInvitation::house_id.eq(house.id) & HouseInvitation::invitee_user_id.eq(invitee.id) & HouseInvitation::status.eq("pending") & HouseInvitation::expires_at.gt(laravel::now().timestamp())).exists().await? {
        laravel::validation::invalid!(email => "Ya existe una invitación pendiente para este correo.");
    }
    let house_id=house.id; let invitee_id=invitee.id; let inviter_id=auth.id;
    db::query!("INSERT INTO house_invitations (house_id,inviter_user_id,invitee_user_id,status,expires_at,created_at,updated_at) VALUES ({house_id},{inviter_id},{invitee_id},'pending',NOW()+INTERVAL '7 days',NOW(),NOW())")
        .statement().await?;
    laravel::mail::to((&invitee.email,&invitee.name)).send(laravel::mail::Message::new().subject(format!("Invitación a {}",house.name)).text(format!("{} te invitó a colaborar en {}. Inicia sesión y revisa tus invitaciones.",auth.name,house.name))).await?;
    Ok(Json(json!({"invited":true,"email":invitee.email})))
}

pub async fn invitations(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let user_id=auth.id;
    let rows=db::query!("SELECT i.id,i.house_id,h.name AS house_name,u.name AS inviter_name,i.expires_at FROM house_invitations i JOIN houses h ON h.id=i.house_id JOIN users u ON u.id=i.inviter_user_id WHERE i.invitee_user_id={user_id} AND i.status='pending' AND i.expires_at>NOW()").select_as::<Value>().await?;
    Ok(Json(json!({"invitations":rows})))
}

pub async fn accept(auth: Authenticated<User>, house_invitation: HouseInvitation) -> laravel::Result<Json<Value>> {
    if house_invitation.invitee_user_id!=auth.id || house_invitation.status!="pending" || house_invitation.expires_at <= laravel::now().timestamp() { return Err(laravel::abort(404)); }
    let house_id=house_invitation.house_id; let user_id=auth.id; let id=house_invitation.id;
    db::query!("INSERT INTO house_memberships (house_id,user_id,created_at,updated_at) VALUES ({house_id},{user_id},NOW(),NOW()) ON CONFLICT (house_id,user_id) DO NOTHING").statement().await?;
    db::query!("UPDATE house_invitations SET status='accepted',updated_at=NOW() WHERE id={id} AND invitee_user_id={user_id} AND status='pending' AND expires_at>NOW()").statement().await?;
    Ok(Json(json!({"accepted":true,"house_id":house_id})))
}

pub async fn decline(auth: Authenticated<User>, house_invitation: HouseInvitation) -> laravel::Result<Json<Value>> {
    if house_invitation.invitee_user_id!=auth.id || house_invitation.status!="pending" || house_invitation.expires_at <= laravel::now().timestamp() { return Err(laravel::abort(404)); }
    let id=house_invitation.id; let user_id=auth.id;
    db::query!("UPDATE house_invitations SET status='declined',updated_at=NOW() WHERE id={id} AND invitee_user_id={user_id}").statement().await?;
    Ok(Json(json!({"declined":true})))
}

pub async fn destroy(auth: Authenticated<User>, house: House, membership: HouseMembership) -> laravel::Result<Json<Value>> {
    houses::authorize_owner(&auth,&house).await?;
    if membership.house_id!=house.id || house.owner_user_id==Some(membership.user_id) { return Err(laravel::abort(404)); }
    membership.delete().await?;
    Ok(Json(json!({"deleted":true})))
}
