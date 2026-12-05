CREATE TABLE assistant_requests (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX assistant_requests_user_created_idx
    ON assistant_requests (user_id, created_at DESC);
