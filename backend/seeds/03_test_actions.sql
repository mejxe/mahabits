-- Test goals with actions for mejxe (user_id = 0), for local development.
-- Post to `actions` with "special": true to run them.

INSERT INTO goals(id_name, display_name, unit, user_id, created_at, read_only) VALUES
('actions', 'Goal with actions', 'pages', 0, '2026-12-20', 0),
('actinc', 'Increment target', 'pages', 0, '2026-12-20', 0),
('actset', 'Set target', 'pages', 0, '2026-12-20', 0),
('acttaken', 'Set target, already taken', 'pages', 0, '2026-12-20', 0);

-- On 2026-12-31 actinc is incremented from 10 and acttaken gives a warning.
INSERT INTO contributions(date, value, goal_id)
SELECT '2026-12-31', 10, id FROM goals WHERE user_id = 0 AND id_name IN ('actinc', 'acttaken');

INSERT INTO goal_actions(goal_id, action_goal_id, kind)
SELECT main.id, target.id, CASE target.id_name WHEN 'actinc' THEN 'increment' ELSE 'set' END
FROM goals main JOIN goals target ON target.user_id = main.user_id
WHERE main.user_id = 0 AND main.id_name = 'actions'
  AND target.id_name IN ('actinc', 'actset', 'acttaken');
