-- Each time the problem shows up again
CREATE TABLE occurrences (
  id            INTEGER PRIMARY KEY,
  problem_id    INTEGER NOT NULL REFERENCES problems(id),
  command       TEXT,
  cwd           TEXT,
  repo          TEXT,
  seen_at       TEXT NOT NULL
);