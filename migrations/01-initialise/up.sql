CREATE TABLE IF NOT EXISTS shows (
    id TEXT PRIMARY KEY,
    name TEXT,
    status TEXT,
    created_at DATETIME NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL
);

CREATE TABLE IF NOT EXISTS seasons (
    id TEXT PRIMARY KEY,
    name TEXT,
    episodes INTEGER,
    show_id TEXT NOT NULL,
    created_at DATETIME NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (show_id)
        REFERENCES shows (id)
);

CREATE TABLE IF NOT EXISTS film_series (
    id TEXT PRIMARY KEY,
    name TEXT,
    description TEXT,
    created_at DATETIME NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL
);

CREATE TABLE IF NOT EXISTS films (
    id TEXT PRIMARY KEY,
    name TEXT,
    description TEXT,
    status TEXT,
    series_id TEXT,
    created_at DATETIME NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (series_id) REFERENCES film_series (id)
);

CREATE TABLE IF NOT EXISTS anime_series (
    id TEXT PRIMARY KEY,
    name TEXT,
    description TEXT,
    episodes INTEGER,
    anime_id TEXT NOT NULL,
    created_at DATETIME NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL
    FOREIGN KEY (anime_id)
        REFERENCES anime (id)
);

CREATE TABLE IF NOT EXISTS anime (
    id TEXT PRIMARY KEY,
    name TEXT,
    description TEXT,
    status TEXT,
    created_at DATETIME NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
);