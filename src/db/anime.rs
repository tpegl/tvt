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
pub struct AnimeSeries {
    pub id: String,
    pub name: String,
    pub episodes: u32,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Anime {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: Status,
    pub series: Option<Vec<AnimeSeries>>,
}

impl AnimeSeries {
    pub fn add(
        name: &String,
        anime_id: &Uuid,
        episodes: u32,
        description: Option<&String>,
        context: &ContextV7,
        tx: &Transaction,
    ) -> Result<()> {
        let series_uuid = Uuid::new_v7(Timestamp::now(context));
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        tx.execute(
            "INSERT INTO anime_series (id, name, episodes, description, anime_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                series_uuid.to_string(),
                name,
                episodes,
                description,
                anime_id,
                now
            ],
        )
        .expect("Failed to insert into seasons");

        let checked_description = match description {
            Some(found_description) => found_description,
            None => &"None set".to_string(),
        };

        Ok(())
    }

    pub fn get(name: &String) -> Result<AnimeSeries, rusqlite::Error> {
        let mut conn = Connection::open("tvt.db")?;

        let tx = conn.transaction().unwrap();
        let mut stmt = tx
            .prepare("SELECT id, name, description FROM anime_series WHERE name=:name")
            .expect("Failed to build season statement");
        let series = stmt.query_one(&[(":name", name)], |row| {
            Ok(AnimeSeries {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                episodes: row.get(3)?,

            })
        });

        series
    }
}

impl Anime {
    pub fn add(
        name: &String,
        description: &String,
        series: Option<&String>,
        series_description: Option<&String>,
        episodes: Option<Vec<u32>>,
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
            let mut found_series = AnimeSeries::get(series_name);
            if found_series.is_err() {
                println!("Couldn't find a matching series. Creating instead...");
                found_series = AnimeSeries::add(series_name, series_description, &context, &tx);
            } else {
                println!("Found series is NOT an error {:?}", found_series);
            }

            let anime_series = found_series.unwrap();
            tx.execute(
                "INSERT INTO animes (id, name, description, status, series_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id_string, name, description, stat, anime_series.id, now]
            ).expect("Failed to insert into shows");
        } else {
            tx.execute(
                "INSERT INTO animes (id, name, status, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id_string.clone(), name, stat, now],
            )
            .expect("Failed to insert into animes");
        }

        tx.commit().unwrap();
        Ok(())
    }

    pub fn list() -> Result<()> {
        let mut conn = Connection::open("tvt.db").expect("Failed to open DB");
        let tx = conn.transaction().expect("Failed to get a transaction");

        let mut count = 0;

        let mut stmt = tx
            .prepare("SELECT id, name, description, status, series_id FROM animes")
            .expect("Failed to prepare animes statement");
        let anime_iter = stmt.query_map([], |row| {
            count += 1;
            Ok(Anime {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                status: row.get(3)?,
                series_id: row.get(4)?,
            })
        })?;

        for anime in anime_iter {
            let found_anime = anime.expect("Failed to find anime");

            if found_anime.clone().series_id.is_empty() {
                println!("Found anime: {:?}", found_anime);
            } else {
                let mut season_stmt = tx
                    .prepare("SELECT id, name, description FROM anime_series WHERE id=:series_id")
                    .expect("Failed to build season statement");
                let series = season_stmt.query_one(
                    &[(
                        ":series_id",
                        found_anime.clone().series_id.to_string().as_str(),
                    )],
                    |row| {
                        Ok(AnimeSeries {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            description: row.get(2)?,
                        })
                    },
                )?;
                println!("Found anime: {:?} in series {:?}", found_anime, series);
            }
        }

        println!("Found {} animes", count);

        Ok(())
    }
}
