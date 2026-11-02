-- A fix for a problem; a problem can have several
CREATE TABLE solutions (
  id            INTEGER PRIMARY KEY,
  problem_id    INTEGER NOT NULL REFERENCES problems(id),
  summary       TEXT NOT NULL,   -- one line: what fixed it
  body          TEXT,            -- markdown: why, steps, links
  repo          TEXT,            -- remote URL or path
  branch        TEXT,
  commit_sha    TEXT,
  files_changed TEXT,            -- JSON list
  created_at    TEXT NOT NULL
);