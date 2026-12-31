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
       frequency TEXT CHECK (frequency IN ('daily', 'weekly', 'monthly')),
       hardcore INTEGER NOT NULL DEFAULT 0 CHECK (hardcore in (0,1) AND (hardcore = 0 OR frequency IS NOT NULL)),
       read_only INTEGER NOT NULL CHECK (read_only in (0, 1)),
       UNIQUE (user_id, id_name)
);

CREATE TABLE contributions (
       id INTEGER PRIMARY KEY NOT NULL,
       date TEXT NOT NULL,
       value INTEGER NOT NULL CHECK (value >= 0),
       goal_id INTEGER NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
       UNIQUE(date, goal_id)
);
