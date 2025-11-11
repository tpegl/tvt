use clap::{Arg, Command};

fn list() -> Command {
    Command::new("list").about("List all shows and seasons in database")
}

fn shows_add() -> Command {
    Command::new("add")
        .about("Add new shows to the database")
        .args([
            Arg::new("name")
                .short('n')
                .long("name")
                .help("Name of the show to add")
                .required(true),
            Arg::new("seasons")
                .short('s')
                .long("seasons")
                .help("Number of seasons of the show")
                .default_value("1")
                .value_parser(clap::value_parser!(u32)),
            Arg::new("episodes")
                .short('e')
                .long("episodes")
                .value_delimiter(',')
                .help("Number of episodes per season, comma delimited: e.g. 8,12,8,9")
                .default_value("1")
                .num_args(1),
            Arg::new("status")
                .short('t')
                .long("status")
                .help("What status your watching of the show is in. e.g. watching, finished, pending, stopped")
                .default_value("pending")
        ])
}

fn shows_edit() -> Command {
    Command::new("edit")
        .about("Edit existing shows in database")
        .args([
            Arg::new("name")
                .short('n')
                .long("name")
                .help("Name of the show to edit")
                .required(true),
            Arg::new("data")
                .short('d')
                .long("data")
                .help("JSON data representing the object key:values to edit")
                .conflicts_with("key"),
            Arg::new("key")
                .short('k')
                .long("key")
                .help("Which key to change")
                .requires("value"),
            Arg::new("value")
                .short('v')
                .long("value")
                .help("What value to change key to")
                .requires("key"),
        ])
}

fn films_add() -> Command {
    Command::new("add")
        .about("Add new films to the database")
        .args([
            Arg::new("name")
                .short('n')
                .long("name")
                .help("Name of the film to add")
                .required(true),
            Arg::new("description")
                .short('d')
                .long("description")
                .help("A short description of the film")
                .required(false),
            Arg::new("series")
                .short('s')
                .long("series")
                .help("Name of the series of films")
                .required(false),
            Arg::new("description")
                .short('d')
                .long("description")
                .help("A short description of the film series")
                .required(false),
            Arg::new("status")
                .short('t')
                .long("status")
                .help("What status your watching of the film is in. e.g. watching, finished, pending, stopped")
                .default_value("pending")
        ])
}

fn films_edit() -> Command {
    Command::new("edit")
        .about("Edit existing films in database")
        .args([
            Arg::new("name")
                .short('n')
                .long("name")
                .help("Name of the films to edit")
                .required(true),
            Arg::new("data")
                .short('d')
                .long("data")
                .help("JSON data representing the object key:values to edit")
                .conflicts_with("key"),
            Arg::new("key")
                .short('k')
                .long("key")
                .help("Which key to change")
                .requires("value"),
            Arg::new("value")
                .short('v')
                .long("value")
                .help("What value to change key to")
                .requires("key"),
        ])
}

fn anime_add() -> Command {
    Command::new("add")
        .about("Add new anime to the database")
        .args([
            Arg::new("name")
                .short('n')
                .long("name")
                .help("Name of the anime to add")
                .required(true),
            Arg::new("description")
                .short('d')
                .long("description")
                .help("A short description of the anime")
                .required(false),
            Arg::new("episodes")
                .short('e')
                .long("episodes")
                .value_delimiter(',')
                .help("Number of episodes per season, comma delimited: e.g. 8,12,8,9")
                .default_value("1"),
            Arg::new("series")
                .short('s')
                .long("series")
                .help("Name of the series of anime")
                .required(false),
            Arg::new("description")
                .short('d')
                .long("description")
                .help("A short description of the anime series")
                .required(false),
            Arg::new("status")
                .short('t')
                .long("status")
                .help("What status your watching of the anime is in. e.g. watching, finished, pending, stopped")
                .default_value("pending")
        ])
}

fn anime_edit() -> Command {
    Command::new("edit").about("Edit existing anime").args([
        Arg::new("name")
            .short('n')
            .long("name")
            .help("Name of the anime to edit")
            .required(true),
        Arg::new("data")
            .short('d')
            .long("data")
            .help("JSON data representing the object key:values to edit")
            .conflicts_with("key"),
        Arg::new("key")
            .short('k')
            .long("key")
            .help("Which key to change")
            .requires("value"),
        Arg::new("value")
            .short('v')
            .long("value")
            .help("Which value to change the supplied key to")
            .requires("key"),
    ])
}

fn delete() -> Command {
    Command::new("delete")
        .about("Delete item from database")
        .arg(
            Arg::new("name")
                .short('n')
                .long("name")
                .help("The name of the item to delete"),
        )
}

pub fn shows() -> Command {
    Command::new("shows")
        .about("Interact with the tv shows you've added")
        .version("0.0.1")
        .subcommands([shows_add(), shows_edit(), delete(), list()])
}

pub fn films() -> Command {
    Command::new("films")
        .about("Interact with the films you've added")
        .version("0.0.1")
        .subcommands([films_add(), films_edit(), delete(), list()])
}

pub fn anime() -> Command {
    Command::new("anime")
        .about("Interact with anime you've added")
        .version("0.0.1")
        .subcommands([anime_add(), anime_edit(), delete()])
}

pub fn init() -> Command {
    Command::new("init")
        .about("Initialise the project database")
        .version("0.0.1")
}
