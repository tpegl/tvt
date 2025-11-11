extern crate strum;

#[macro_use]
extern crate log;
extern crate clap;
extern crate strum_macros;

use clap::{ColorChoice, Command};

mod commands;
mod db;
mod enums;

use db::{anime::Anime, films::Film, init::init, shows::Show};

fn main() {
    let matches = Command::new("tvt")
        .version("0.0.1")
        .color(ColorChoice::Always)
        .about("TV/Film watch tracker")
        .subcommand_required(true)
        .subcommands([commands::shows(), commands::films(), commands::init()])
        .get_matches();

    if let Some(_init_matches) = matches.subcommand_matches("init") {
        debug!("Initialising database...");
        let _ = init();
        debug!("Initialised!");
    } else if let Some(shows_matches) = matches.subcommand_matches("shows") {
        if let Some(add_matches) = shows_matches.subcommand_matches("add") {
            let name = add_matches
                .get_one::<String>("name")
                .expect("Name required");
            let seasons = add_matches.get_one::<u32>("seasons");
            let episodes = add_matches
                .get_many::<String>("episodes")
                .into_iter()
                .flatten()
                .collect::<Vec<_>>();
            let status = add_matches.get_one::<String>("status");

            let episodes = episodes
                .iter()
                .map(|e| e.parse::<u32>().expect("Failed to parse"))
                .collect::<Vec<u32>>();

            let _ = Show::add(name, seasons.cloned(), Some(episodes), status.cloned());
            debug!("Name {}", name);
        } else if let Some(_list_matches) = shows_matches.subcommand_matches("list") {
            let _ = Show::list();
        }
    } else if let Some(films_matches) = matches.subcommand_matches("films") {
        if let Some(add_matches) = films_matches.subcommand_matches("add") {
            let default_none_string = "None set".to_string();
            let name = add_matches
                .get_one::<String>("name")
                .expect("Name required");
            let description = add_matches.get_one::<String>("description");
            let series = add_matches.get_one::<String>("series");
            let series_description = add_matches.get_one::<String>("series_description");
            let status = add_matches.get_one::<String>("status");

            let _ = Film::add(
                name,
                description.unwrap_or(&default_none_string.clone()),
                series,
                series_description,
                status.cloned(),
            );
            debug!("Name {}", name);
        } else if let Some(_list_matches) = films_matches.subcommand_matches("list") {
            let _ = Film::list();
        }
    } else if let Some(anime_matches) = matches.subcommand_matches("anime") {
        if let Some(add_matches) = anime_matches.subcommand_matches("add") {
            let name = add_matches
                .get_one::<String>("name")
                .expect("Name required");
            debug!("Name {}", name);
        }
    } else {
        debug!("Unknown subcommand tried");
    }
}
