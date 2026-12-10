-- Notifications, reusable identity numbers and new-device alerts.

-- BVN and NIN are both needed by the payment provider: one verifies the
-- customer, the other is required to open a naira or USD account. The raw
-- numbers are sealed with the app encryption key.
ALTER TABLE users ADD COLUMN IF NOT EXISTS kyc_bvn_ciphertext BYTEA;
ALTER TABLE users ADD COLUMN IF NOT EXISTS kyc_bvn_masked TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS kyc_bvn_verified_at TIMESTAMPTZ;
ALTER TABLE users ADD COLUMN IF NOT EXISTS kyc_nin_ciphertext BYTEA;
ALTER TABLE users ADD COLUMN IF NOT EXISTS kyc_nin_masked TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS kyc_nin_verified_at TIMESTAMPTZ;

-- A stable per-install identifier so the same phone is recognised on every
-- sign-in while a different phone is treated as a new device.
ALTER TABLE sessions ADD COLUMN IF NOT EXISTS device_id TEXT;

ALTER TABLE email_otps DROP CONSTRAINT IF EXISTS email_otps_purpose_check;
ALTER TABLE email_otps ADD CONSTRAINT email_otps_purpose_check
    CHECK (purpose IN ('signup', 'reset', 'device'));

CREATE TABLE IF NOT EXISTS notifications (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kind        TEXT NOT NULL,
    title       TEXT NOT NULL,
    body        TEXT NOT NULL,
    data        JSONB NOT NULL DEFAULT '{}'::jsonb,
    read_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS notifications_user_idx
    ON notifications (user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS notifications_unread_idx
    ON notifications (user_id) WHERE read_at IS NULL;
