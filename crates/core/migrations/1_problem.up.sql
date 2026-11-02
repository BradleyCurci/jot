-- A distinct problem, identified by its normalized error
CREATE TABLE problems (
  id            INTEGER PRIMARY KEY,
  title         TEXT NOT NULL,
  raw_error     TEXT NOT NULL,    -- original output, kept verbatim
  fingerprint   TEXT NOT NULL,    -- normalized form used for matching
  fp_version    INTEGER NOT NULL, -- which normalization algorithm made it
  tool          TEXT,             -- e.g. "cargo", "npm", "xcodebuild"
  created_at    TEXT NOT NULL
);