-- Personal API tokens. Only a salted SHA-256 digest of the secret is stored
-- (same scheme as sessions); revoking a token deletes its row.
CREATE TABLE IF NOT EXISTS api_tokens (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    prefix TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    expires_at INTEGER,
    last_used_at INTEGER
);

CREATE INDEX IF NOT EXISTS idx_api_tokens_user_id
    ON api_tokens(user_id);
