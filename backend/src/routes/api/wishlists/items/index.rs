use rocket::serde::json::Json;
use rocket::{get, post};
use rocket_db_pools::Connection;
use sea_orm::QueryOrder;
use sea_orm::{ModelTrait, Set, entity::prelude::*};

use crate::db::pool::Db;
use crate::entities::{users, wishlist_items};
use crate::rocket_anyhow::Result as RocketResult;
use crate::routes::api::wishlist_items::id::AddWishlistItem;
use crate::routes::api::wishlists::id::find_wishlist;

#[get("/wishlists/<list_id>/items")]
pub async fn get(
    user: users::Model,
    db: Connection<Db>,
    list_id: i32,
) -> Option<Json<Vec<wishlist_items::Model>>> {
    let wishlist = find_wishlist(list_id, &db, user).await;

    let items = wishlist?
        .find_related(wishlist_items::Entity)
        .order_by_asc(wishlist_items::Column::Index)
        .all(&*db)
        .await;

    match items {
        Ok(items) => Some(Json(items)),
        Err(_) => None,
    }
}

#[post("/wishlists/<id>/items", data = "<form>")]
pub async fn post(
    user: users::Model,
    db: Connection<Db>,
    form: Json<AddWishlistItem<'_>>,
    id: i32,
) -> RocketResult<Json<wishlist_items::Model>> {
    // make the new item
    let item = wishlist_items::ActiveModel {
        name: Set(form.name.to_owned()),
        notes: Set(form.notes.clone().map(|value| value.to_string())),
        url: Set(form.url.map(|value| value.to_owned())),
        quantity: Set(form.quantity),
        wishlist_id: Set(id),
        owner_id: Set(user.id),
        ..Default::default()
    };

    let item = item.reorder(&db, -1).await?;
    let item = item.insert(&*db).await?;

    Ok(Json(item))
}
