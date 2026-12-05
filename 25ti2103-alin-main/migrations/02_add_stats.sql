ALTER TABLE player_saves
ADD COLUMN spotted_count INTEGER NOT NULL DEFAULT 0 CHECK (spotted_count >= 0);
