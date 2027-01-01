CREATE TABLE IF NOT EXISTS users

id UUID PRIMARY KEY DEFAULT gen_random_uuid()
email TEXT NOT NULL
password_hash TEXT
status TEXT NOT NULL DEFAULT 'active'
CHECK (status IN ('active', 'locked', 'disabled'))
token_version INTEGER NOT NULL DEFAULT 1
email_verified_at TIMESTAMTZ
created_at TIMESTAMPTZ NOT NULL DEFAULT now()
updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
