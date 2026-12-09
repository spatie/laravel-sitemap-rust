use std::hash::{DefaultHasher, Hash, Hasher};

pub fn migrations() -> laravel::db::Migrations {
    let mut build = DefaultHasher::new();
    include_str!("2026_11_30_000000_create_posts.rs").hash(&mut build);
    laravel::db::Migrations::__new(
        build.finish(),
        cfg!(test),
        vec![laravel::db::__Migration::__new(
            "2026_11_30_000000_create_posts",
            laravel::db::__Step::Transaction(|tx| {
                Box::pin(async move {
                    tx.schema()
                        .create("posts", |table| {
                            table.id();
                            table.string("slug");
                            table.boolean("published");
                        })
                        .await
                })
            }),
        )],
    )
}
