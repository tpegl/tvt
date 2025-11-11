use std::str::FromStr;
use std::string::ToString;

use chrono::Utc;
use rusqlite::{params, Connection, Result, Transaction};
use serde::{Deserialize, Serialize};
use uuid::ContextV7;
use uuid::{
    timestamp::{context, Timestamp},
    Uuid,
};

use crate::enums::Status;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FilmSeries {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Film {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: Status,
    pub series_id: String,
}

impl FilmSeries {
    pub fn add(
        name: &String,
        description: Option<&String>,
        context: &ContextV7,
        tx: &Transaction,
    ) -> Result<FilmSeries> {
        let series_uuid = Uuid::new_v7(Timestamp::now(context));
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        tx.execute(
            "INSERT INTO film_series (id, name, description, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![series_uuid.to_string(), name, description, now],
        )
        .expect("Failed to insert into seasons");

        let checked_description = match description {
            Some(found_description) => found_description,
            None => &"None set".to_string(),
        };

        Ok(FilmSeries {
            id: series_uuid.to_string(),
            name: name.clone(),
            description: Some((*checked_description.clone()).to_string()),
        })
    }

    pub fn get(name: &String) -> Result<FilmSeries, rusqlite::Error> {
        let mut conn = Connection::open("tvt.db")?;

        let tx = conn.transaction().unwrap();
        let mut stmt = tx
            .prepare("SELECT id, name, description FROM film_series WHERE name=:name")
            .expect("Failed to build season statement");
        let series = stmt.query_one(&[(":name", name)], |row| {
            Ok(FilmSeries {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
            })
        });

        series
    }
}

impl Film {
    pub fn add(
        name: &String,
        description: &String,
        series: Option<&String>,
        series_description: Option<&String>,
        status: Option<String>,
    ) -> Result<()> {
        let stat = Status::from_str(status.unwrap_or("pending".to_string()).as_str())
            .expect("Failed to parse status");
        let context = context::ContextV7::new();

        let uuid = Uuid::new_v7(Timestamp::now(&context));
        let id_string = uuid.to_string();
        let mut conn = Connection::open("tvt.db")?;

        let tx = conn.transaction()?;

        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        println!("Series? {:?}", series);

        if series.is_some() {
            let series_name = series.expect("Failed to extract string from series name");
            let mut found_series = FilmSeries::get(series_name);
            if found_series.is_err() {
                println!("Couldn't find a matching series. Creating instead...");
                found_series = FilmSeries::add(series_name, series_description, &context, &tx);
            } else {
                println!("Found series is NOT an error {:?}", found_series);
            }

            let film_series = found_series.unwrap();
            tx.execute(
                "INSERT INTO films (id, name, description, status, series_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id_string, name, description, stat, film_series.id, now]
            ).expect("Failed to insert into shows");
        } else {
            tx.execute(
                "INSERT INTO films (id, name, status, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id_string.clone(), name, stat, now],
            )
            .expect("Failed to insert into films");
        }

        tx.commit().unwrap();
        Ok(())
    }

    pub fn list() -> Result<()> {
        let mut conn = Connection::open("tvt.db").expect("Failed to open DB");
        let tx = conn.transaction().expect("Failed to get a transaction");

        let mut count = 0;

        let mut stmt = tx
            .prepare("SELECT id, name, description, status, series_id FROM films")
            .expect("Failed to prepare films statement");
        let film_iter = stmt.query_map([], |row| {
            count += 1;
            Ok(Film {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                status: row.get(3)?,
                series_id: row.get(4)?,
            })
        })?;

        for film in film_iter {
            let found_film = film.expect("Failed to find film");

            if found_film.clone().series_id.is_empty() {
                println!("Found film: {:?}", found_film);
            } else {
                let mut season_stmt = tx
                    .prepare("SELECT id, name, description FROM film_series WHERE id=:series_id")
                    .expect("Failed to build season statement");
                let series = season_stmt.query_one(
                    &[(
                        ":series_id",
                        found_film.clone().series_id.to_string().as_str(),
                    )],
                    |row| {
                        Ok(FilmSeries {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            description: row.get(2)?,
                        })
                    },
                )?;
                println!("Found film: {:?} in series {:?}", found_film, series);
            }
        }

        println!("Found {} films", count);

        Ok(())
    }
}
