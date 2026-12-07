-- KovaPay mobile backend — initial schema.
-- Every monetary value is stored as NUMERIC, never floating point.

CREATE TABLE IF NOT EXISTS users (
    id                    UUID PRIMARY KEY,
    email                 TEXT NOT NULL,
    full_name             TEXT NOT NULL,
    phone_number          TEXT,
    password_hash         TEXT NOT NULL,
    pin_hash              TEXT,
    pin_updated_at        TIMESTAMPTZ,
    pin_failed_attempts   INTEGER NOT NULL DEFAULT 0,
    pin_locked_until      TIMESTAMPTZ,
    email_verified_at     TIMESTAMPTZ,
    kyc_status            TEXT NOT NULL DEFAULT 'unverified',
    kyc_reference         TEXT,
    kyc_full_name         TEXT,
    kyc_id_type           TEXT,
    kyc_id_masked         TEXT,
    kyc_verified_at       TIMESTAMPTZ,
    kova_user_ulid        TEXT,
    kova_key_id           TEXT,
    kova_key_ciphertext   BYTEA,
    kova_env              TEXT NOT NULL,
    kova_provisioned_at   TIMESTAMPTZ,
    status                TEXT NOT NULL DEFAULT 'active',
    closed_at             TIMESTAMPTZ,
    close_reason          TEXT,
    last_login_at         TIMESTAMPTZ,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT users_status_check CHECK (status IN ('active', 'closed')),
    CONSTRAINT users_kyc_check CHECK (kyc_status IN ('unverified', 'verified', 'rejected'))
);

CREATE UNIQUE INDEX IF NOT EXISTS users_email_lower_key ON users (lower(email));

CREATE TABLE IF NOT EXISTS sessions (
    id                  UUID PRIMARY KEY,
    user_id             UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    refresh_hash        TEXT NOT NULL,
    device_name         TEXT,
    platform            TEXT,
    ip_address          TEXT,
    user_agent          TEXT,
    expires_at          TIMESTAMPTZ NOT NULL,
    revoked_at          TIMESTAMPTZ,
    last_used_at        TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS sessions_user_idx ON sessions (user_id, created_at DESC);
CREATE UNIQUE INDEX IF NOT EXISTS sessions_refresh_key ON sessions (refresh_hash);

CREATE TABLE IF NOT EXISTS email_otps (
    id            UUID PRIMARY KEY,
    user_id       UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    purpose       TEXT NOT NULL,
    code_hash     TEXT NOT NULL,
    sent_to       TEXT NOT NULL,
    attempts      INTEGER NOT NULL DEFAULT 0,
    expires_at    TIMESTAMPTZ NOT NULL,
    consumed_at   TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT email_otps_purpose_check CHECK (purpose IN ('signup', 'reset'))
);

CREATE INDEX IF NOT EXISTS email_otps_user_purpose_idx
    ON email_otps (user_id, purpose, created_at DESC);

CREATE TABLE IF NOT EXISTS devices (
    id            UUID PRIMARY KEY,
    user_id       UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    push_token    TEXT NOT NULL,
    platform      TEXT NOT NULL,
    app_version   TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS devices_token_key ON devices (push_token);
CREATE INDEX IF NOT EXISTS devices_user_idx ON devices (user_id);

-- Single-use proof that a PIN was entered moments ago (required for money movement).
CREATE TABLE IF NOT EXISTS txn_tokens (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    expires_at  TIMESTAMPTZ NOT NULL,
    used_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS txn_tokens_user_idx ON txn_tokens (user_id, created_at DESC);

CREATE TABLE IF NOT EXISTS wallets (
    id              UUID PRIMARY KEY,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kova_wallet_id  TEXT NOT NULL,
    network         TEXT NOT NULL,
    asset           TEXT,
    token_standard  TEXT,
    label           TEXT NOT NULL,
    address         TEXT NOT NULL,
    auto_convert    BOOLEAN NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (user_id, kova_wallet_id)
);

CREATE INDEX IF NOT EXISTS wallets_user_idx ON wallets (user_id, created_at DESC);

CREATE TABLE IF NOT EXISTS virtual_accounts (
    id                  UUID PRIMARY KEY,
    user_id             UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kova_ulid           TEXT NOT NULL,
    account_reference   TEXT,
    account_number      TEXT NOT NULL,
    account_name        TEXT NOT NULL,
    bank_name           TEXT NOT NULL,
    bank_code           TEXT,
    currency            TEXT NOT NULL,
    status              TEXT NOT NULL DEFAULT 'active',
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (user_id, kova_ulid)
);

CREATE INDEX IF NOT EXISTS virtual_accounts_user_idx ON virtual_accounts (user_id, currency);

CREATE TABLE IF NOT EXISTS transactions (
    id                  UUID PRIMARY KEY,
    user_id             UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kind                TEXT NOT NULL,
    status              TEXT NOT NULL,
    amount              NUMERIC(24, 8) NOT NULL,
    currency            TEXT NOT NULL,
    asset               TEXT,
    network             TEXT,
    reference           TEXT NOT NULL,
    external_reference  TEXT,
    counterparty        TEXT,
    description         TEXT,
    metadata            JSONB NOT NULL DEFAULT '{}'::jsonb,
    occurred_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (user_id, reference)
);

CREATE INDEX IF NOT EXISTS transactions_user_time_idx
    ON transactions (user_id, occurred_at DESC);

CREATE TABLE IF NOT EXISTS idempotency_keys (
    id            UUID PRIMARY KEY,
    user_id       UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    endpoint      TEXT NOT NULL,
    key           TEXT NOT NULL,
    request_hash  TEXT NOT NULL,
    status_code   INTEGER NOT NULL,
    response      JSONB NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (user_id, endpoint, key)
);

CREATE TABLE IF NOT EXISTS webhook_events (
    id               UUID PRIMARY KEY,
    event_type       TEXT NOT NULL,
    signature_valid  BOOLEAN NOT NULL DEFAULT FALSE,
    user_id          UUID REFERENCES users (id) ON DELETE SET NULL,
    payload          JSONB NOT NULL,
    processed_at     TIMESTAMPTZ,
    received_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS webhook_events_received_idx ON webhook_events (received_at DESC);

CREATE TABLE IF NOT EXISTS audit_logs (
    id          UUID PRIMARY KEY,
    user_id     UUID REFERENCES users (id) ON DELETE SET NULL,
    action      TEXT NOT NULL,
    ip_address  TEXT,
    user_agent  TEXT,
    metadata    JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS audit_logs_user_idx ON audit_logs (user_id, created_at DESC);
