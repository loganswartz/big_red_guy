#[macro_use]
extern crate rocket;

use rocket::{
    Build, Rocket,
    fairing::{self, AdHoc},
    fs::{FileServer, relative},
};
use rocket_db_pools::Database;

use big_red_guy::{
    config::AppConfig,
    db::pool::Db,
    queue::TaskQueue,
    routes::{
        api::{
            self as api, default as api_default, forgot_password, login, logout, me, register,
            reset_password,
        },
        default, statics,
    },
};
use migration::MigratorTrait;

#[allow(clippy::result_large_err)]
async fn run_migrations(rocket: Rocket<Build>) -> fairing::Result {
    let conn = &Db::fetch(&rocket).unwrap().conn;
    let Ok(_) = migration::Migrator::up(conn, None).await else {
        return Err(rocket);
    };

    Ok(rocket)
}

#[launch]
fn rocket() -> _ {
    let config = AppConfig::figment();

    // create an async task queue
    let queue = TaskQueue::init();

    rocket::custom(config)
        .attach(AdHoc::config::<AppConfig>())
        .attach(Db::init())
        .attach(AdHoc::try_on_ignite("Migrations", run_migrations))
        .manage(queue.clone())
        .attach(AdHoc::on_liftoff("Start Queue", move |_| {
            Box::pin(async move { TaskQueue::start(queue) })
        }))
        .mount("/", routes![default::get, statics::get])
        .mount(
            "/public/uploads",
            FileServer::from(relative!("../frontend/public/uploads")).rank(14),
        )
        .mount(
            "/api",
            routes![
                api_default::get,
                register::post,
                logout::post,
                login::post,
                forgot_password::post,
                reset_password::post,
                api::wishlists::index::get,
                api::wishlists::index::post,
                api::wishlists::id::get,
                api::wishlists::id::put,
                api::wishlists::items::index::get,
                api::wishlists::items::index::post,
                api::wishlist_items::id::put,
                api::wishlist_items::id::delete,
                api::parties::index::get,
                api::parties::index::post,
                api::parties::id::get,
                api::parties::id::put,
                // api::fulfillments::index::post,
                // api::fulfillments::id::index::put,
                // api::fulfillments::id::index::delete,
                // api::wishlists::index::get,
                // api::wishlists::index::post,
                // api::wishlists::id::index::get,
                // api::wishlists::id::index::put,
                // api::wishlists::id::items::index::get,
                // api::wishlists::id::items::index::post,
                // api::wishlist_items::id::index::put,
                // api::wishlist_items::id::index::delete,
                // api::wishlist_items::id::fulfillments::get,
                // api::wishlist_items::id::reorder::put,
                // api::parties::index::get,
                // api::parties::index::post,
                // api::parties::id::index::get,
                // api::parties::id::index::put,
                // api::parties::id::wishlists::index::get,
                // api::parties::id::wishlists::id::get,
                // api::parties::id::wishlists::id::put,
                // api::parties::id::wishlists::id::delete,
                // api::parties::id::users::index::get,
                // api::parties::id::users::id::get,
                // api::parties::id::users::id::put,
                // api::parties::id::users::id::delete,
                // api::parties::id::users::add::put,
                // api::parties::id::fulfillments::get,
            ],
        )
        .mount(
            "/api/me",
            routes![
                me::index::get,
                me::pfp::put,
                me::fulfillments::index::post,
                me::fulfillments::id::index::put,
                me::fulfillments::id::index::delete,
                me::wishlists::index::get,
                me::wishlists::index::post,
                me::wishlists::id::index::get,
                me::wishlists::id::index::put,
                me::wishlists::id::items::index::get,
                me::wishlists::id::items::index::post,
                me::wishlist_items::id::index::put,
                me::wishlist_items::id::index::delete,
                me::wishlist_items::id::fulfillments::get,
                me::wishlist_items::id::reorder::put,
                me::parties::index::get,
                me::parties::index::post,
                me::parties::id::index::get,
                me::parties::id::index::put,
                me::parties::id::wishlists::index::get,
                me::parties::id::wishlists::id::get,
                me::parties::id::wishlists::id::put,
                me::parties::id::wishlists::id::delete,
                me::parties::id::users::index::get,
                me::parties::id::users::id::get,
                me::parties::id::users::id::put,
                me::parties::id::users::id::delete,
                me::parties::id::users::add::put,
                me::parties::id::fulfillments::get,
            ],
        )
}
