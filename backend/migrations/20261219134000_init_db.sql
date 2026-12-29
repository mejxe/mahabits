CREATE TABLE users (
       id INTEGER PRIMARY KEY NOT NULL,
       username TEXT NOT NULL UNIQUE,
       display_name TEXT NOT NULL,
       api_key BLOB NOT NULL UNIQUE,
       created_at TEXT NOT NULL
);

CREATE TABLE goals (
       id INTEGER PRIMARY KEY NOT NULL,
       id_name TEXT NOT NULL,
       display_name TEXT NOT NULL,
       unit TEXT NOT NULL,
       created_at TEXT NOT NULL,
       user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
       UNIQUE (user_id, id_name)
);

CREATE TABLE contributions (
       id INTEGER PRIMARY KEY NOT NULL,
       date TEXT NOT NULL,
       value INTEGER NOT NULL CHECK (value >= 0),
       goal_id INTEGER NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
       UNIQUE(date, goal_id)
);
