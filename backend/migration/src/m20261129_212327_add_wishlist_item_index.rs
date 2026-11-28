use fractional_index::FractionalIndex;
use sea_orm_migration::prelude::*;

use crate::m20261127_194351_remove_wishlist_assignments_table::Wishlists;

#[derive(DeriveIden)]
pub enum WishlistItems {
    Table,
    Id,
    WishlistId,
    Index,
}

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(WishlistItems::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(WishlistItems::Index)
                            .string()
                            .not_null()
                            .default(""),
                    )
                    .to_owned(),
            )
            .await?;

        let stmt = Query::select()
            .column(Wishlists::Id)
            .from(Wishlists::Table)
            .to_owned();

        let conn = manager.get_connection();
        let wishlists = conn.query_all(&stmt).await?;

        for (wishlist_idx, wishlist_result) in wishlists.iter().enumerate() {
            println!(
                "Processing wishlist {}/{}",
                wishlist_idx + 1,
                wishlists.len()
            );
            let wishlist_id: i32 = wishlist_result.try_get_by(0)?;
            let stmt = Query::select()
                .column(WishlistItems::Id)
                .from(WishlistItems::Table)
                .and_where(Expr::col(WishlistItems::WishlistId).eq(wishlist_id))
                .to_owned();

            let mut current = None;
            let items = conn.query_all(&stmt).await?;
            for (item_idx, item_result) in items.iter().enumerate() {
                println!(
                    "Processing item {}/{} for wishlist {}",
                    item_idx + 1,
                    items.len(),
                    wishlist_id
                );
                let id: i32 = item_result.try_get_by(0)?;
                match current {
                    // first item
                    None => {
                        current = Some(FractionalIndex::default());
                    }
                    // all subsequent items, generate a new index after the previous one
                    Some(prev) => {
                        current = Some(FractionalIndex::new_after(&prev));
                    }
                };
                let index = current.as_ref().unwrap().to_string();

                let stmt = Query::update()
                    .table(WishlistItems::Table)
                    .value(WishlistItems::Index, index)
                    .and_where(Expr::col(WishlistItems::Id).eq(id))
                    .to_owned();

                conn.execute(&stmt).await?;
            }
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(WishlistItems::Table)
                    .drop_column_if_exists(WishlistItems::Index)
                    .to_owned(),
            )
            .await
    }
}
