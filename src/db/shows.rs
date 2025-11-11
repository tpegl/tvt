use std::str::FromStr;
use std::string::ToString;

use chrono::Utc;
use dialoguer::Input;
use rusqlite::{params, Connection, Result, Transaction};
use serde::{Deserialize, Serialize};
use uuid::ContextV7;
use uuid::{
    timestamp::{context, Timestamp},
    Uuid,
};

use crate::enums::Status;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Season {
    pub id: String,
    pub name: String,
    pub episodes: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Show {
    pub id: String,
    pub name: String,
    pub status: Status,
    pub seasons: Option<Vec<Season>>,
}

impl Season {
    pub fn add(
        name: &String,
        show_id: &Uuid,
        episodes: u32,
        context: &ContextV7,
        tx: &Transaction,
    ) -> Result<()> {
        let season_uuid = Uuid::new_v7(Timestamp::now(context));
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        tx.execute(
            "INSERT INTO seasons (id, name, episodes, show_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                season_uuid.to_string(),
                name,
                episodes,
                show_id.clone().to_string(),
                now
            ],
        ).expect("Failed to insert into seasons");

        Ok(())
    }
}

impl Show {
    pub fn add(
        name: &String,
        seasons: Option<u32>,
        episodes: Option<Vec<u32>>,
        status: Option<String>,
    ) -> Result<()> {
        let mut seasons_count = 0;
        let stat = Status::from_str(status.unwrap_or("pending".to_string()).as_str())
            .expect("Failed to parse status");
        let context = context::ContextV7::new();

        let uuid = Uuid::new_v7(Timestamp::now(&context));
        let mut conn = Connection::open("tvt.db")?;

        let tx = conn.transaction()?;

        if seasons.is_none() {
            seasons_count = Input::<u32>::new()
                .with_prompt("How many seasons are there in this show?")
                .default(0)
                .interact()
                .unwrap();
        } else {
            seasons_count = seasons.unwrap();
        }

        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        tx.execute(
            "INSERT INTO shows (id, name, status, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![uuid.to_string(), name, stat, now],
        )
        .expect("Failed to insert into shows");

        if seasons_count > 0 {
            for i in 1..seasons_count {
                let episodes_vec = episodes
                    .clone()
                    .unwrap_or(vec![0, seasons_count.try_into().unwrap()]);
                let mut episodes_count = *episodes_vec
                    .get(i as usize)
                    .expect(format!("Missing episode count for season {}", i).as_str());

                if episodes_count == 0 {
                    episodes_count = Input::<u32>::new()
                        .with_prompt(format!("How many episodes are in season {:?}", i).to_string())
                        .default(0)
                        .interact()
                        .unwrap();
                }

                Season::add(&i.to_string(), &uuid, episodes_count, &context, &tx).unwrap();
            }
        }

        tx.commit().unwrap();
        Ok(())
    }

    pub fn list() -> Result<()> {
        let mut conn = Connection::open("tvt.db").expect("Failed to open DB");
        let tx = conn.transaction().expect("Failed to get a transaction");

        let mut count = 0;

        let mut stmt = tx
            .prepare("SELECT id, name, status FROM shows")
            .expect("Failed to prepare shows statement");
        let show_iter = stmt.query_map([], |row| {
            count += 1;

            let show_id: String = row.get(0)?;

            let mut season_stmt = tx
                .prepare("SELECT id, name, episodes FROM seasons WHERE show_id=:show_id")
                .expect("Failed to build season statement");
            
            let season_iter = season_stmt.query_map(
                &[(":show_id", show_id.clone().to_string().as_str())],
                |row| {
                    Ok(Season {
                        id: show_id.clone(),
                        name: row.get(1)?,
                        episodes: row.get(2)?,
                    })
                },
            )?;

            let seasons_vec = season_iter.map(|s| { s.unwrap() }).collect::<Vec<Season>>();

            Ok(Show {
                id: row.get(0)?,
                name: row.get(1)?,
                status: row.get(2)?,
                seasons: Some(seasons_vec)
            })
        })?;

        for show in show_iter {
            for season in show?.seasons {
                println!("Found season {:?}", season);
            }
        }

        println!("Found {} shows", count);

        Ok(())
    }
}
