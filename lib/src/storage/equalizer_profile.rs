use std::panic::Location;

use rusqlite::Connection;

use crate::devices::DeviceModel;

use super::{Error, type_conversions::SqliteDeviceModel};

pub fn fetch(connection: &Connection, model: DeviceModel, name: String) -> Result<Vec<i16>, Error> {
    let mut query = connection.prepare_cached(
        r#"SELECT volume_adjustments FROM equalizer_profile WHERE device_model = ?1 AND name = ?2"#,
    )?;
    let mut rows = query.query_and_then(
        (SqliteDeviceModel(model), name),
        |row| -> Result<_, Error> {
            let json = row.get_ref(0)?.as_str()?;
            let volume_adjustments: Vec<i16> = serde_json::from_str(json)?;
            Ok(volume_adjustments)
        },
    )?;
    rows.next()
        .ok_or(Error::NotFound {
            location: Location::caller(),
        })
        .flatten()
}

pub fn fetch_all(
    connection: &Connection,
    model: DeviceModel,
) -> Result<Vec<(String, Vec<i16>)>, Error> {
    let mut query = connection.prepare_cached(
        r#"SELECT name, volume_adjustments FROM equalizer_profile WHERE device_model = ?1 ORDER BY name"#,
    )?;
    let rows = query.query([SqliteDeviceModel(model)])?;
    rows.and_then(|row| -> Result<_, Error> {
        let name = row.get(0)?;
        let volume_adjustments_json = row.get_ref(1)?.as_str()?;
        let volume_adjustments: Vec<i16> = serde_json::from_str(volume_adjustments_json)?;
        Ok((name, volume_adjustments))
    })
    .collect::<Result<Vec<_>, _>>()
}

pub fn upsert(
    connection: &Connection,
    model: DeviceModel,
    name: String,
    volume_adjustments: Vec<i16>,
) -> Result<(), Error> {
    let json = serde_json::to_string(&volume_adjustments).map_err(Error::from)?;
    // by calling sqlite's json(...) function, we ensure it is minified so that formatting is standardized, making it okay to
    // perform equality comparisons. this is necessary for the unique index on volume_adjustments.
    connection.execute(
        r#"INSERT INTO equalizer_profile (device_model, name, volume_adjustments)
                VALUES (?1, ?2, json(?3))
            ON CONFLICT(device_model, name) DO UPDATE SET
                volume_adjustments = excluded.volume_adjustments
            ON CONFLICT(device_model, volume_adjustments) DO UPDATE SET
                name = excluded.name
                "#,
        (SqliteDeviceModel(model), name, json),
    )?;
    Ok(())
}

pub fn bulk_upsert(
    connection: &mut Connection,
    model: DeviceModel,
    profiles: Vec<(String, Vec<i16>)>,
) -> Result<(), Error> {
    let tx = connection.transaction()?;
    for (name, volume_adjustments) in profiles {
        upsert(&tx, model, name, volume_adjustments)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn delete(connection: &Connection, model: DeviceModel, name: String) -> Result<(), Error> {
    connection.execute(
        r#"DELETE FROM equalizer_profile WHERE device_model = ?1 AND name = ?2"#,
        (SqliteDeviceModel(model), name),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::migration::{MIGRATIONS, migrate};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, MIGRATIONS).unwrap();
        conn
    }

    #[test]
    fn upsert_fetch_and_delete_round_trip() {
        let conn = setup_db();
        let model = DeviceModel::SoundcoreA3028;

        upsert(&conn, model, "Bass Boost".to_owned(), vec![30, 20, 0]).unwrap();
        let fetched = fetch(&conn, model, "Bass Boost".to_owned()).unwrap();
        assert_eq!(fetched, vec![30, 20, 0]);

        let all = fetch_all(&conn, model).unwrap();
        assert_eq!(all, vec![("Bass Boost".to_owned(), vec![30, 20, 0])]);

        delete(&conn, model, "Bass Boost".to_owned()).unwrap();
        assert!(matches!(
            fetch(&conn, model, "Bass Boost".to_owned()),
            Err(Error::NotFound { .. })
        ));
    }

    #[test]
    fn upsert_updates_name_on_duplicate_values_and_values_on_duplicate_name() {
        let conn = setup_db();
        let model = DeviceModel::SoundcoreA3028;

        upsert(&conn, model, "Profile A".to_owned(), vec![10, 20]).unwrap();
        upsert(&conn, model, "Profile A".to_owned(), vec![15, 25]).unwrap();
        upsert(&conn, model, "Profile B".to_owned(), vec![15, 25]).unwrap();

        let all = fetch_all(&conn, model).unwrap();
        assert_eq!(all, vec![("Profile B".to_owned(), vec![15, 25])]);
    }

    #[test]
    fn bulk_upsert_stores_all_profiles_transactionally() {
        let mut conn = setup_db();
        let model = DeviceModel::SoundcoreA3040;

        bulk_upsert(
            &mut conn,
            model,
            vec![
                ("One".to_owned(), vec![1, 2]),
                ("Two".to_owned(), vec![3, 4]),
            ],
        )
        .unwrap();

        let all = fetch_all(&conn, model).unwrap();
        assert_eq!(
            all,
            vec![
                ("One".to_owned(), vec![1, 2]),
                ("Two".to_owned(), vec![3, 4]),
            ]
        );
    }
}
