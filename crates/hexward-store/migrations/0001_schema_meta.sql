-- Migration 1: the table that records the store's schema version.
-- The version is the row with key = 'version'; a store without this table is at version 0.
CREATE TABLE schema_meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
