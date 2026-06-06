-- Add migration script here
-- Create tasks table

CREATE TABLE IF NOT EXISTS tasks (
  id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title        TEXT NOT NULL CHECK (char_length(title) > 0 AND char_length(title) <= 200),
  description  TEXT NULL CHECK (description IS NULL OR char_length(description) <= 2000),
  status       TEXT NOT NULL CHECK (status IN ('todo', 'in_progress', 'done')),
  due_at       TIMESTAMPTZ NOT NULL,

  created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
