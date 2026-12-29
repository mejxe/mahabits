CREATE TABLE goal_behaviours (
       goal_id INTEGER NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
       kind TEXT NOT NULL,
       config TEXT NOT NULL,
       PRIMARY KEY (goal_id, kind)
);
