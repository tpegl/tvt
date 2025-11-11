use include_dir::{include_dir, Dir};
use rusqlite::Connection;
use rusqlite_migration::Migrations;

static MIGRATION_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/migrations");

pub fn init() {
    println!("MIGRATION_DIR {:?}", MIGRATION_DIR);
    println!("Running migrations...");
    let mut conn = Connection::open("tvt.db").expect("Failed to open database file");

    let migrations = Migrations::from_directory(&MIGRATION_DIR).unwrap();

    // Apply some PRAGMA, often better to do it outside of migrations
    conn.pragma_update_and_check(None, "journal_mode", &"WAL", |_| Ok(()))
        .unwrap();

    println!("Running migrations...");

    migrations.to_latest(&mut conn).expect("Failed to migrate");

    println!("Run migrations!");
}
