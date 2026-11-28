use rocket::{put, serde::json::Json};
use rocket_db_pools::Connection;
use sea_orm::{IntoActiveModel, TryIntoModel, entity::prelude::*};

use crate::bail_msg;
use crate::db::pool::Db;
use crate::entities::{users, wishlist_items};
use crate::rocket_anyhow::Result as RocketResult;

#[put("/wishlist_items/<id>/reorder/<index>")]
pub async fn put(
    user: users::Model,
    db: Connection<Db>,
    id: i32,
    index: isize,
) -> RocketResult<Json<wishlist_items::Model>> {
    let item = wishlist_items::Entity::find_by_id(id).one(&*db).await?;

    let Some(item) = item else {
        bail_msg!("Item not found.");
    };

    if item.owner_id != user.id {
        bail_msg!("Not allowed to modify this item.");
    }

    let item = item.into_active_model().reorder(&db, index).await?;

    let item = item.save(&*db).await?;
    let model = item.try_into_model()?;

    Ok(Json(model))
}
