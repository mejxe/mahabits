CREATE TABLE goal_actions (
       goal_id INTEGER NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
       action_goal_id INTEGER NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
       kind TEXT NOT NULL CHECK (kind IN ('set', 'increment')),
       PRIMARY KEY (goal_id, action_goal_id),
       CHECK (goal_id <> action_goal_id)
);
