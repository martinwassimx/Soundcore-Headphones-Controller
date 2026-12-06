use rusqlite::{Connection, TransactionBehavior};
use tracing::{debug, instrument};

pub enum Migration {
    Sql(&'static str),
}

macro_rules! migration_file {
    ($name:literal) => {
        Migration::Sql(include_str!(concat!("migrations/", $name)))
    };
}

pub const MIGRATIONS: &[Migration] = &[migration_file!("0.sql")];

#[instrument(skip(connection, migrations))]
pub fn migrate(
    connection: &mut Connection,
    migrations: &[Migration],
) -> Result<(), rusqlite::Error> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    let version = usize::try_from(tx.query_row(
        "SELECT user_version FROM pragma_user_version",
        [],
        |row| row.get::<_, u32>(0),
    )?)
    .expect("current migration number should fit within usize");
    debug!("on migration version {version}");

    if version < migrations.len() {
        for (i, migration) in migrations[version..].iter().enumerate() {
            debug!("starting migration {}", version + i);
            match migration {
                Migration::Sql(sql) => {
                    tx.execute_batch(sql)?;
                }
            }
        }
        tx.pragma_update(
            None,
            "user_version",
            u32::try_from(migrations.len()).expect("number of migrations should fit in u32"),
        )?;
        debug!("migrated to {}", migrations.len());
    }
    tx.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrate_is_idempotent_and_sets_user_version() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, MIGRATIONS).unwrap();
        migrate(&mut conn, MIGRATIONS).unwrap();

        let version: u32 = conn
            .query_row("SELECT user_version FROM pragma_user_version", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(version as usize, MIGRATIONS.len());
    }

    #[test]
    fn migrate_rolls_back_on_invalid_sql() {
        let mut conn = Connection::open_in_memory().unwrap();
        let bad_migrations = [Migration::Sql("CREATE TABLE ok(id INT); INVALID SQL;")];
        assert!(migrate(&mut conn, &bad_migrations).is_err());

        let version: u32 = conn
            .query_row("SELECT user_version FROM pragma_user_version", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(version, 0);
    }
}
