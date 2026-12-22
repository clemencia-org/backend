CREATE TABLE auth_tokens (
        jti UUID PRIMARY KEY,
        id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        hash TEXT NOT NULL,
        expires TIMESTAMPTZ NOT NULL
);

CREATE INDEX idx_auth_tokens_id ON auth_tokens(id);
