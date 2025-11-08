pub mod gearbot_note {
    use chrono::Utc;
    use sea_orm::DeriveEntityModel;
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "gearbot_note")]
    pub struct Model {
        #[sea_orm(primary_key)]
        id: i32,
        name: String,
        author_discord_id: u64,
        #[sea_orm(column_type = "Text")]
        pub content: String,
        #[sea_orm(column_type = "Text", nullable)]
        desc: String,
        #[sea_orm(default_expr = "Expr::current_timestamp()")]
        addition_date: chrono::DateTime<Utc>,
    }

    impl ActiveModelBehavior for ActiveModel {}
}
