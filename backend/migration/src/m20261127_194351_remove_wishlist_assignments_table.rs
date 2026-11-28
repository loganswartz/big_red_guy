use crate::{
    m20220101_000001_create_user_table::Users,
    m20221103_141655_add_lists::WishlistItemListAssignments, short_fk,
};
use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let wishlist_items_wishlists = short_fk(
            WishlistItems::Table,
            WishlistItems::WishlistId,
            Wishlists::Table,
            Wishlists::Id,
        );
        let wishlist_items_owner = short_fk(
            WishlistItems::Table,
            WishlistItems::OwnerId,
            Users::Table,
            Users::Id,
        );
        let conn = manager.get_connection();

        // disable foreign keys so we can drop the table and rename in place
        conn.execute_unprepared("PRAGMA foreign_keys = OFF;")
            .await?;

        // add the new column as nullable to the existing table so we can pre-populate it
        manager
            .alter_table(
                Table::alter()
                    .table(WishlistItems::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(WishlistItems::WishlistId)
                            .big_unsigned()
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;

        // migrate wishlist_id over to existing wishlist_items
        let stmt = Query::update()
            .table(WishlistItems::Table)
            .value(
                WishlistItems::WishlistId,
                Expr::col((
                    WishlistItemListAssignments::Table,
                    WishlistItemListAssignments::WishlistId,
                )),
            )
            .from(WishlistItemListAssignments::Table)
            .cond_where(
                Expr::col((
                    WishlistItemListAssignments::Table,
                    WishlistItemListAssignments::WishlistItemId,
                ))
                .eq(Expr::col((WishlistItems::Table, WishlistItems::Id))),
            )
            .to_owned();

        conn.execute(&stmt).await?;

        // recreate table with new column
        manager
            .create_table(
                Table::create()
                    .table("_new_wishlist_items")
                    .if_not_exists()
                    .col(
                        ColumnDef::new(WishlistItems::Id)
                            .big_unsigned()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(WishlistItems::WishlistId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(wishlist_items_wishlists)
                            .from(WishlistItems::Table, WishlistItems::WishlistId)
                            .to(Wishlists::Table, Wishlists::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(
                        ColumnDef::new(WishlistItems::OwnerId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(wishlist_items_owner)
                            .from(WishlistItems::Table, WishlistItems::OwnerId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(ColumnDef::new(WishlistItems::Name).string().not_null())
                    .col(ColumnDef::new(WishlistItems::Notes).string())
                    .col(ColumnDef::new(WishlistItems::Url).string())
                    .col(ColumnDef::new(WishlistItems::Quantity).big_unsigned())
                    .col(
                        ColumnDef::new(WishlistItems::CreatedAt)
                            .date_time()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        // copy data over to the new table
        let stmt = Query::insert()
            .into_table("_new_wishlist_items")
            .columns([
                WishlistItems::Id,
                WishlistItems::WishlistId,
                WishlistItems::OwnerId,
                WishlistItems::Name,
                WishlistItems::Notes,
                WishlistItems::Url,
                WishlistItems::Quantity,
            ])
            .values([
                Expr::col((WishlistItems::Table, WishlistItems::Id)),
                Expr::col((WishlistItems::Table, WishlistItems::WishlistId)),
                Expr::col((WishlistItems::Table, WishlistItems::OwnerId)),
                Expr::col((WishlistItems::Table, WishlistItems::Name)),
                Expr::col((WishlistItems::Table, WishlistItems::Notes)),
                Expr::col((WishlistItems::Table, WishlistItems::Url)),
                Expr::col((WishlistItems::Table, WishlistItems::Quantity)),
            ])
            .unwrap()
            .select_from(
                Query::select()
                    .from(WishlistItems::Table)
                    .column(WishlistItems::Id)
                    .column(WishlistItems::WishlistId)
                    .column(WishlistItems::OwnerId)
                    .column(WishlistItems::Name)
                    .column(WishlistItems::Notes)
                    .column(WishlistItems::Url)
                    .column(WishlistItems::Quantity)
                    .take(),
            )
            .unwrap()
            .to_owned();
        conn.execute(&stmt).await?;

        // drop the old table
        manager
            .drop_table(
                Table::drop()
                    .table(WishlistItemListAssignments::Table)
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(WishlistItems::Table).to_owned())
            .await?;

        // rename the new table to the old table name
        manager
            .rename_table(
                Table::rename()
                    .table("_new_wishlist_items", WishlistItems::Table)
                    .to_owned(),
            )
            .await?;

        // re-enable foreign keys
        let result = conn
            .query_all_raw(Statement::from_string(
                conn.get_database_backend(),
                "PRAGMA foreign_key_check;".to_owned(),
            ))
            .await?;
        if !result.is_empty() {
            return Err(DbErr::Custom(
                "Foreign key check failed after migration".to_owned(),
            ));
        };

        conn.execute_unprepared("PRAGMA foreign_keys = ON;").await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let wishlist_item_list_assignment_wishlist = short_fk(
            WishlistItemListAssignments::Table,
            WishlistItemListAssignments::WishlistId,
            Wishlists::Table,
            Wishlists::Id,
        );
        let wishlist_item_list_assignment_items = short_fk(
            WishlistItemListAssignments::Table,
            WishlistItemListAssignments::WishlistItemId,
            WishlistItems::Table,
            WishlistItems::Id,
        );
        let wishlist_items_owner = short_fk(
            WishlistItems::Table,
            WishlistItems::OwnerId,
            Users::Table,
            Users::Id,
        );
        let conn = manager.get_connection();

        // disable foreign keys so we can drop the table and rename in place
        conn.execute_unprepared("PRAGMA foreign_keys = OFF;")
            .await?;

        // recreate the wishlist_item_list_assignments table
        manager
            .create_table(
                Table::create()
                    .table(WishlistItemListAssignments::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(WishlistItemListAssignments::WishlistId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(wishlist_item_list_assignment_wishlist)
                            .from(
                                WishlistItemListAssignments::Table,
                                WishlistItemListAssignments::WishlistId,
                            )
                            .to(Wishlists::Table, Wishlists::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(
                        ColumnDef::new(WishlistItemListAssignments::WishlistItemId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(wishlist_item_list_assignment_items)
                            .from(
                                WishlistItemListAssignments::Table,
                                WishlistItemListAssignments::WishlistItemId,
                            )
                            .to(WishlistItems::Table, WishlistItems::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .primary_key(
                        Index::create()
                            .col(WishlistItemListAssignments::WishlistId)
                            .col(WishlistItemListAssignments::WishlistItemId),
                    )
                    .to_owned(),
            )
            .await?;

        // copy data back to wishlist_item_list_assignments
        let stmt = Query::insert()
            .into_table(WishlistItemListAssignments::Table)
            .columns([
                WishlistItemListAssignments::WishlistId,
                WishlistItemListAssignments::WishlistItemId,
            ])
            .values([
                Expr::col((WishlistItems::Table, WishlistItems::WishlistId)),
                Expr::col((WishlistItems::Table, WishlistItems::Id)),
            ])
            .unwrap()
            .select_from(
                Query::select()
                    .from(WishlistItems::Table)
                    .column(WishlistItems::WishlistId)
                    .column(WishlistItems::Id)
                    .take(),
            )
            .unwrap()
            .to_owned();
        conn.execute(&stmt).await?;

        // recreate wishlist_items without wishlist_id and created_at columns
        manager
            .create_table(
                Table::create()
                    .table("_new_wishlist_items")
                    .if_not_exists()
                    .col(
                        ColumnDef::new(WishlistItems::Id)
                            .big_unsigned()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(WishlistItems::OwnerId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(wishlist_items_owner)
                            .from(WishlistItems::Table, WishlistItems::OwnerId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(ColumnDef::new(WishlistItems::Name).string().not_null())
                    .col(ColumnDef::new(WishlistItems::Notes).string())
                    .col(ColumnDef::new(WishlistItems::Url).string())
                    .col(ColumnDef::new(WishlistItems::Quantity).big_unsigned())
                    .to_owned(),
            )
            .await?;

        // copy data over to the new table
        let stmt = Query::insert()
            .into_table("_new_wishlist_items")
            .columns([
                WishlistItems::Id,
                WishlistItems::OwnerId,
                WishlistItems::Name,
                WishlistItems::Notes,
                WishlistItems::Url,
                WishlistItems::Quantity,
            ])
            .values([
                Expr::col((WishlistItems::Table, WishlistItems::Id)),
                Expr::col((WishlistItems::Table, WishlistItems::OwnerId)),
                Expr::col((WishlistItems::Table, WishlistItems::Name)),
                Expr::col((WishlistItems::Table, WishlistItems::Notes)),
                Expr::col((WishlistItems::Table, WishlistItems::Url)),
                Expr::col((WishlistItems::Table, WishlistItems::Quantity)),
            ])
            .unwrap()
            .select_from(
                Query::select()
                    .from(WishlistItems::Table)
                    .column(WishlistItems::Id)
                    .column(WishlistItems::OwnerId)
                    .column(WishlistItems::Name)
                    .column(WishlistItems::Notes)
                    .column(WishlistItems::Url)
                    .column(WishlistItems::Quantity)
                    .take(),
            )
            .unwrap()
            .to_owned();
        conn.execute(&stmt).await?;

        // drop the old table
        manager
            .drop_table(Table::drop().table(WishlistItems::Table).to_owned())
            .await?;

        // rename the new table to the old table name
        manager
            .rename_table(
                Table::rename()
                    .table("_new_wishlist_items", WishlistItems::Table)
                    .to_owned(),
            )
            .await?;

        // re-enable foreign keys
        let result = conn
            .query_all_raw(Statement::from_string(
                conn.get_database_backend(),
                "PRAGMA foreign_key_check;".to_owned(),
            ))
            .await?;
        if !result.is_empty() {
            return Err(DbErr::Custom(
                "Foreign key check failed after migration".to_owned(),
            ));
        };

        conn.execute_unprepared("PRAGMA foreign_keys = ON;").await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
pub enum WishlistItems {
    Table,
    Id,
    WishlistId,
    OwnerId,
    Name,
    Notes,
    Url,
    Quantity,
    CreatedAt,
}

#[derive(DeriveIden)]
pub enum Wishlists {
    Table,
    Id,
}
