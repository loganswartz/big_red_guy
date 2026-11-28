use sea_orm_migration::prelude::*;

use crate::{
    m20220101_000001_create_user_table::Users, m20221102_220210_add_parties_table::Parties,
    short_fk,
};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let fk_wishlist_owner = short_fk(
            Wishlists::Table,
            Wishlists::OwnerId,
            Users::Table,
            Users::Id,
        );
        let fk_wishlist_items_owner = short_fk(
            WishlistItems::Table,
            WishlistItems::OwnerId,
            Users::Table,
            Users::Id,
        );
        let fk_wishlist_item_list_assignment_wishlist = short_fk(
            WishlistItemListAssignments::Table,
            WishlistItemListAssignments::WishlistId,
            Wishlists::Table,
            Wishlists::Id,
        );
        let fk_wishlist_item_list_assignment_items = short_fk(
            WishlistItemListAssignments::Table,
            WishlistItemListAssignments::WishlistItemId,
            WishlistItems::Table,
            WishlistItems::Id,
        );
        let fk_wishlist_item_user_fulfillment_user = short_fk(
            WishlistItemUserFulfillments::Table,
            WishlistItemUserFulfillments::UserId,
            Users::Table,
            Users::Id,
        );
        let fk_wishlist_item_user_fulfillment_items = short_fk(
            WishlistItemUserFulfillments::Table,
            WishlistItemUserFulfillments::WishlistItemId,
            WishlistItems::Table,
            WishlistItems::Id,
        );
        let fk_wishlist_party_assignment_wishlist = short_fk(
            WishlistPartyAssignments::Table,
            WishlistPartyAssignments::WishlistId,
            Wishlists::Table,
            Wishlists::Id,
        );
        let fk_wishlist_party_assignment_party = short_fk(
            WishlistPartyAssignments::Table,
            WishlistPartyAssignments::PartyId,
            Parties::Table,
            Parties::Id,
        );

        manager
            .create_table(
                Table::create()
                    .table(Wishlists::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Wishlists::Id)
                            .big_unsigned()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Wishlists::OwnerId).big_unsigned().not_null())
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(fk_wishlist_owner)
                            .from(Wishlists::Table, Wishlists::OwnerId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(ColumnDef::new(Wishlists::Name).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(WishlistItems::Table)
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
                            .name(fk_wishlist_items_owner)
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
                            .name(fk_wishlist_item_list_assignment_wishlist)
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
                            .name(fk_wishlist_item_list_assignment_items)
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

        manager
            .create_table(
                Table::create()
                    .table(WishlistItemUserFulfillments::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(WishlistItemUserFulfillments::Id)
                            .big_unsigned()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(WishlistItemUserFulfillments::UserId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(fk_wishlist_item_user_fulfillment_user)
                            .from(
                                WishlistItemUserFulfillments::Table,
                                WishlistItemUserFulfillments::UserId,
                            )
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(
                        ColumnDef::new(WishlistItemUserFulfillments::WishlistItemId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(fk_wishlist_item_user_fulfillment_items)
                            .from(
                                WishlistItemUserFulfillments::Table,
                                WishlistItemUserFulfillments::WishlistItemId,
                            )
                            .to(WishlistItems::Table, WishlistItems::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(
                        ColumnDef::new(WishlistItemUserFulfillments::Quantity)
                            .big_unsigned()
                            .default(1),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(WishlistPartyAssignments::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(WishlistPartyAssignments::WishlistId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(fk_wishlist_party_assignment_wishlist)
                            .from(
                                WishlistPartyAssignments::Table,
                                WishlistPartyAssignments::WishlistId,
                            )
                            .to(Wishlists::Table, Wishlists::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .col(
                        ColumnDef::new(WishlistPartyAssignments::PartyId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .foreign_key(
                        sea_query::ForeignKey::create()
                            .name(fk_wishlist_party_assignment_party)
                            .from(
                                WishlistPartyAssignments::Table,
                                WishlistPartyAssignments::PartyId,
                            )
                            .to(Parties::Table, Parties::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .primary_key(
                        Index::create()
                            .col(WishlistPartyAssignments::WishlistId)
                            .col(WishlistPartyAssignments::PartyId),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let wishlist_owner = short_fk(
            Wishlists::Table,
            Wishlists::OwnerId,
            Users::Table,
            Users::Id,
        );
        let wishlist_items_owner = short_fk(
            WishlistItems::Table,
            WishlistItems::OwnerId,
            Users::Table,
            Users::Id,
        );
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
        let wishlist_item_user_fulfillment_user = short_fk(
            WishlistItemUserFulfillments::Table,
            WishlistItemUserFulfillments::UserId,
            Users::Table,
            Users::Id,
        );
        let wishlist_item_user_fulfillment_items = short_fk(
            WishlistItemUserFulfillments::Table,
            WishlistItemUserFulfillments::WishlistItemId,
            WishlistItems::Table,
            WishlistItems::Id,
        );
        let wishlist_party_assignment_wishlist = short_fk(
            WishlistPartyAssignments::Table,
            WishlistPartyAssignments::WishlistId,
            Wishlists::Table,
            Wishlists::Id,
        );
        let wishlist_party_assignment_party = short_fk(
            WishlistPartyAssignments::Table,
            WishlistPartyAssignments::PartyId,
            Parties::Table,
            Parties::Id,
        );

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_owner)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_items_owner)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_item_list_assignment_wishlist)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_item_list_assignment_items)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_item_user_fulfillment_user)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_item_user_fulfillment_items)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_party_assignment_wishlist)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                sea_query::ForeignKey::drop()
                    .name(wishlist_party_assignment_party)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(Table::drop().table(Wishlists::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(WishlistItems::Table).to_owned())
            .await?;

        manager
            .drop_table(
                Table::drop()
                    .table(WishlistItemListAssignments::Table)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(
                Table::drop()
                    .table(WishlistItemUserFulfillments::Table)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(
                Table::drop()
                    .table(WishlistPartyAssignments::Table)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }
}

/// Learn more at https://docs.rs/sea-query#iden
#[derive(DeriveIden)]
pub enum Wishlists {
    Table,
    Id,
    OwnerId,
    Name,
}

#[derive(DeriveIden)]
pub enum WishlistItems {
    Table,
    Id,
    OwnerId,
    Name,
    Notes,
    Url,
    Quantity,
}

#[derive(DeriveIden)]
pub enum WishlistItemListAssignments {
    Table,
    WishlistId,
    WishlistItemId,
}

#[derive(DeriveIden)]
pub enum WishlistItemUserFulfillments {
    Table,
    Id,
    UserId,
    WishlistItemId,
    Quantity,
}

#[derive(DeriveIden)]
pub enum WishlistPartyAssignments {
    Table,
    WishlistId,
    PartyId,
}
