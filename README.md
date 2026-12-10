# KovaPay Mobile

A native Android app for KovaPay (https://kovapay.online) built with **Rust + Dioxus**, backed by a
Rust/Axum service that holds the KovaPay API key so it never ships inside the APK.

Crypto arrives on your wallet addresses, settles into your naira ledger, and from there you can
withdraw to any Nigerian bank, or fund a crypto send. NGN and USD virtual accounts, identity
verification and account closure are all first-class.

---

## Why there are three crates

| Crate     | Role |
|-----------|------|
| `backend` | Axum API, Postgres, KovaPay proxy, PIN approvals, auth, push |
| `client`  | UI-agnostic HTTP client, domain models, formatting, QR, validation (host-testable) |
| `app`     | Dioxus 0.7 mobile UI |

The KovaPay docs are explicit that API keys must never live in client code, so the app never talks to
KovaPay directly. On registration the backend provisions a KovaPay user, obtains its API key through
`POST /v1/auth/api-key`, seals it with AES-256-GCM and stores only the ciphertext. Every subsequent
call is proxied server-side.

## Security model

* **Password** — Argon2id, never logged.
* **4-digit PIN** — Argon2id plus a server-side pepper. Required to unlock the app and to authorise
  every movement of money or account deletion.
* **Transaction approvals** — `POST /v1/auth/pin/verify` returns a single-use `X-Transaction-Token`
  (5 minutes). The backend stores its digest in `txn_tokens`, enforces one use, and only marks it
  consumed after the upstream KovaPay call succeeds.
* **Idempotency** — every send/withdraw carries an `Idempotency-Key`, so a retry after a network
  failure cannot double-spend.
* **Sessions** — short-lived access JWT bound to a session row, plus opaque rotating refresh tokens
  stored hashed. Signing out revokes the session.
* **Email codes** — 6-digit OTPs stored as keyed SHA-256 digests with expiry, one live code per
  purpose (`signup`, `reset`). Registration and password reset both require a verified code.
* **Rate limits** — per-IP and per-identity buckets on login, OTP and PIN endpoints.
* **Audit trail** — every sensitive action is written to `audit_logs`.

## Running the backend

```bash
cp .env.example .env
# fill APP_ENCRYPTION_KEY and APP_JWT_SECRET (openssl rand -hex 32)
docker compose up -d db
cargo run -p kovapay-api          # runs migrations on start
```

`KOVAPAY_MOCK=true` (the default) keeps everything local: an in-memory simulator inside
`backend/src/kovapay.rs` provides wallets, ledger, virtual accounts, withdrawals, banks and identity
verification, keyed per API key. Set it to `false` and provide real KovaPay keys via the
`/v1/auth/api-key` flow to talk to `sandbox.kovapay.online` or `api.kovapay.online`
(`KOVAPAY_ENV=sandbox|live`).

Without SMTP configured, verification codes are returned as `debug_code` and shown inside the app so
local testing never stalls.

The simulator cannot know a bank account holder, so `POST /v1/banks/validate` only returns a fixed
placeholder name while `KOVAPAY_MOCK=true`. Set `KOVAPAY_MOCK=false` against the sandbox to get the
real holder name from `sandbox.kovapay.online` (test NUBAN `0123456789` with Access Bank `044`).
Accounts created while the simulator was on hold mock API keys, so create a new account after the
switch.

### Banks, identity and notifications

The withdraw screen lists only the banks the provider returns from `GET /v1/banks`; the bundled NIP
snapshot in `backend/src/banks.rs` is a fallback for when that call fails, because a mixed list sends
bank codes the provider does not recognise ("Invalid bank provided").

KovaPay opens naira and USD accounts from a verified BVN. A customer who verified with a NIN adds the
BVN from Profile → Identity (`POST /v1/kyc/identities`); the number is sealed with
`APP_ENCRYPTION_KEY` and reused for every account request. USD accounts also send
`"permanent": "true"` (the provider rejects the JSON boolean).

Every money and security event writes to `notifications` and is pushed through FCM when a service
account is configured (`GET /v1/notifications`, `POST /v1/notifications/{id}/read`,
`POST /v1/notifications/read-all`). Admins send a platform update with
`POST /v1/admin/notifications` and the `x-admin-token` header.

Sign-in allows one device per account. A login from a different install is blocked, the owner is
emailed an alert with a 6-digit approval code, and the app accepts that code to approve the device.

### Environment

| Variable | Purpose |
|----------|---------|
| `DATABASE_URL` | Postgres connection string |
| `BIND_ADDR` | Listen address (default `127.0.0.1:8080`) |
| `PUBLIC_BASE_URL` | Public origin, used for callbacks |
| `APP_ENCRYPTION_KEY` | 32 bytes hex — seals KovaPay API keys |
| `APP_JWT_SECRET` | 32 bytes hex — signs access tokens |
| `KOVAPAY_ENV` | `sandbox` or `live` |
| `KOVAPAY_MOCK` | `true` for the in-process simulator |
| `KOVAPAY_WEBHOOK_SECRET` | Verifies `POST /webhooks/kovapay` |
| `SMTP_*` | OTP delivery |
| `FCM_SERVICE_ACCOUNT_FILE` | Firebase service account for push |
| `ADMIN_TOKEN` | Enables `POST /v1/admin/notifications` (send `x-admin-token`) |
| `CORS_ORIGINS` | Only needed for a web build |

## Building the Android app

The app is compiled with the Dioxus CLI and the Android NDK:

```bash
export ANDROID_HOME=$HOME/Android/Sdk
export NDK_HOME=$HOME/Android/Sdk/ndk/27.0.12077973
# Gradle needs a full JDK (javac), not a headless JRE.
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64
export PATH=$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH
export CC_aarch64_linux_android=aarch64-linux-android24-clang
export AR_aarch64_linux_android=llvm-ar
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=aarch64-linux-android24-clang

# Point the app at your backend. From a physical phone this must be the build machine's LAN
# address (phone and computer on the same Wi-Fi); 10.0.2.2 only exists inside the emulator.
export KOVAPAY_API_URL=http://<your-lan-ip>:8080

dx build --platform android --target aarch64-linux-android
# APK: target/dx/kovapay/debug/android/app/app/build/outputs/apk/debug/app-debug.apk
```

`dx` generates the Android project's network policy and only allows cleartext HTTP to `127.0.0.1`,
so for a phone talking to `http://<lan-ip>:8080` the generated policy has to allow that host and the
APK repackaged:

```bash
# target/dx/kovapay/debug/android/app/app/src/main/res/xml/network_security_config.xml — add
# <base-config cleartextTrafficPermitted="true" /> (debug builds only), then:
cd target/dx/kovapay/debug/android/app && ./gradlew assembleDebug --offline
```

The backend also has to listen on an address the phone can reach, e.g. `BIND_ADDR=<your-lan-ip>:8080`
or `0.0.0.0:8080` in `.env`. Binding `127.0.0.1` is only reachable from the computer itself.

The first Gradle run downloads its distribution and the Android Gradle plugin, so it takes a while and
needs network access. A ready debug APK built here lives at `dist/kovapay-1.0.0-arm64-debug.apk`
(`online.kovapay.mobile`, `arm64-v8a`). It is `debug`-signed; install it with
`adb install -r dist/kovapay-1.0.0-arm64-debug.apk`.

`armv7-linux-androideabi` is also installed for older devices.
`app/Dioxus.toml` sets the bundle id `online.kovapay.mobile`, min SDK 24.

### Launcher icon and splash

`dx` generates the Android project with the stock Dioxus/robot icon, so the logo has to be written
into that generated project after every build:

```bash
dx build --platform android --target aarch64-linux-android --package kovapay-app
python3 scripts/android_branding.py      # app/assets/icon.png -> mipmap + Android 12 splash theme
cd target/dx/kovapay/debug/android/app && ./gradlew assembleDebug --offline
```

`scripts/android_branding.py` writes `ic_launcher` (48..192 px), `ic_launcher_round`, the adaptive
foreground (108dp densities), the adaptive-icon XML, the white background colour and the Android 12
splash theme. Run it again after any `dx build`, because the generated project is rebuilt.

The API base is chosen at build time from `KOVAPAY_API_URL`, falling back to `http://10.0.2.2:8080`.
Ship a release build with the HTTPS origin of your backend — an HTTPS backend needs no cleartext
exception at all.

## What the app does

* **Onboarding** — register, verify the 6-digit email code, choose a 4-digit PIN, then identity
  verification (BVN / NIN / vNIN).
* **Dashboard** — naira ledger balance (hideable), Send / Receive / Withdraw, wallet strip, recent
  activity.
* **Wallets** — create an address per network/asset, see the full address with a scannable QR code
  and a copy button, remove a wallet.
* **Send** — pick a wallet, scan a QR or paste an address, get a naira quote (rate, fee, total debit),
  review, then authorise with the PIN.
* **Receive** — virtual account numbers (NGN, USD) with copy, plus wallet addresses. In sandbox mode
  accounts can be funded from the app.
* **Withdraw** — bank list, account-name resolution, fee preview, PIN approval, status screen.
* **Activity** — paginated transaction history grouped by day.
* **Profile / Security** — identity status, change PIN, change password (password + PIN), active
  device sessions with revocation, preferences, sign out, and account closure.
* **Account closure** — refused while the ledger still holds funds; otherwise deletes the KovaPay
  user, purges wallets and virtual accounts, revokes sessions and anonymises the local record.

## Backend API surface (consumed by the app)

```
POST   /v1/auth/register               POST /v1/auth/verify-email
POST   /v1/auth/resend-otp             POST /v1/auth/login
POST   /v1/auth/refresh                POST /v1/auth/logout
POST   /v1/auth/pin                    POST /v1/auth/pin/verify
POST   /v1/auth/pin/change             POST /v1/auth/password/forgot
POST   /v1/auth/password/reset         POST /v1/auth/password/change
GET    /v1/me                          PATCH/DELETE /v1/me
GET    /v1/me/security                 DELETE /v1/me/sessions/{id}
POST   /v1/me/device
GET    /v1/kyc                         POST /v1/kyc/verify
GET    /v1/catalog                     GET/POST /v1/wallets
GET    /v1/wallets/{id}/balance        DELETE /v1/wallets/{id}
GET    /v1/dashboard                   GET /v1/ledger
GET    /v1/transactions                GET /v1/crypto/quote
POST   /v1/crypto/send
GET/POST /v1/virtual-accounts          GET /v1/banks
POST   /v1/banks/resolve               POST /v1/withdrawals/fee
POST   /v1/withdrawals                 GET /v1/withdrawals/{reference}
POST   /v1/sandbox/fund                POST /webhooks/kovapay
GET    /healthz
```

## Tests

```bash
cargo test -p kovapay-client      # formatting, validation, QR, session persistence
cargo test -p kovapay-api         # security primitives, normalisation, catalog
```

## Known limitations

* **Push notifications** need a Firebase project and `google-services.json`. The backend implements
  FCM HTTP v1 fully (service-account OAuth, cached token) and the app registers a token via the
  Android host's `window.__kovaPushToken`. Until the host injects one — and the Gradle project includes
  the Firebase messaging dependency — delivery falls back to refresh-on-open. Nothing else depends on
  it.
* **Camera QR scanning** uses `getUserMedia` + `BarcodeDetector` inside the Android WebView. That
  requires a secure origin (HTTPS) and an up-to-date WebView; otherwise the sheet falls back to
  pasting the address, which always works.
* **Bank list** — the KovaPay sandbox returns `501` for `/v1/banks`, so the backend serves a
  bundled NIP snapshot (`backend/src/banks.rs`, regenerate with `scripts/update_banks.py`) and merges
  the provider list into it when the live key answers. The withdraw screen picks from that list with
  a search box inside the dropdown, and resolves the account name through
  `POST /v1/banks/resolve` (which proxies `/v1/banks/validate`).
* The bundled `KOVAPAY_MOCK` simulator is for local development only; it moves no real money.
