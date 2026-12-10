//! KovaPay design tokens and the single stylesheet used by every screen.
//! Palette is taken from the marketing site: growth green on charcoal, warm
//! off-white surfaces, hairline borders, no gradients beyond a subtle radial.

pub const GREEN: &str = "#00D05A";
pub const GREEN_DEEP: &str = "#006400";
pub const INK: &str = "#052A17";
pub const CHARCOAL: &str = "#1A2B23";
pub const SURFACE: &str = "#FFFFFF";

pub const THEME_CSS: &str = r#"
:root {
  --green: #2BEA7A;
  --green-600: #18D86A;
  --green-700: #0FB85A;
  --green-deep: #0A6A3A;
  --ink: #ECF8F1;
  --charcoal: #EAF6EF;
  --charcoal-soft: #D7EAE0;
  --bg: #07110D;
  --surface: rgba(255,255,255,.08);
  --surface-2: rgba(255,255,255,.05);
  --line: rgba(255,255,255,.10);
  --line-strong: rgba(255,255,255,.18);
  --muted: rgba(226,244,232,.66);
  --muted-2: rgba(226,244,232,.46);
  --danger: #FF6B6B;
  --danger-soft: rgba(255,107,107,.12);
  --amber: #F2C46D;
  --amber-soft: rgba(242,196,109,.12);
  --radius-lg: 26px;
  --radius: 20px;
  --radius-sm: 14px;
  --shadow-card: 0 18px 40px -28px rgba(0,0,0,.65), inset 0 1px 0 rgba(255,255,255,.10);
  --shadow-float: 0 24px 60px -20px rgba(0,0,0,.7), inset 0 1px 0 rgba(255,255,255,.12);
  --font: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
}

*, *::before, *::after { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }

html, body {
  margin: 0;
  padding: 0;
  background: #050C09;
  color: #EEF8F2;
  font-family: var(--font);
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
  overscroll-behavior-y: none;
}

input, button, textarea, select { font-family: inherit; font-size: inherit; color: inherit; }
button { cursor: pointer; }
a { color: #7AE7A8; text-decoration: none; }

.app {
  position: relative;
  width: 100%;
  max-width: 520px;
  min-height: 100dvh;
  margin: 0 auto;
  background:
    radial-gradient(900px 500px at 100% -10%, rgba(43,234,122,.16), transparent 55%),
    radial-gradient(500px 300px at -10% 20%, rgba(120,255,190,.08), transparent 60%),
    linear-gradient(180deg, #0A1712 0%, #07110D 45%, #050D0A 100%);
  display: flex;
  flex-direction: column;
  overflow-x: hidden;
}
.app::before {
  content: "";
  position: fixed; top: -120px; right: -80px; width: 320px; height: 320px; border-radius: 50%;
  background: radial-gradient(circle at 30% 30%, rgba(90,255,160,.18), rgba(0,208,90,0) 68%);
  filter: blur(10px); pointer-events: none; z-index: 0;
}
.app::after {
  content: "";
  position: fixed; bottom: 18%; left: -100px; width: 260px; height: 260px; border-radius: 50%;
  background: radial-gradient(circle at 40% 40%, rgba(255,255,255,.07), rgba(255,255,255,0) 70%);
  filter: blur(6px); pointer-events: none; z-index: 0;
}

.screen {
  position: relative;
  flex: 1;
  display: flex;
  flex-direction: column;
  padding: calc(16px + env(safe-area-inset-top)) 20px calc(124px + env(safe-area-inset-bottom));
  animation: screen-in .32s cubic-bezier(.2,.8,.2,1);
  background: transparent;
  color: #EEF8F2;
}
.screen--flush { padding-left: 0; padding-right: 0; }
.screen--pad-none { padding-top: 0; }
.screen--dark {
  background: transparent;
  color: #EEF8F2;
}

@keyframes screen-in {
  from { opacity: 0; transform: translateY(6px); }
  to { opacity: 1; transform: none; }
}

/* ── Typography ─────────────────────────────────────────────────────────── */
.h1 { font-size: 30px; line-height: 1.14; letter-spacing: -.028em; font-weight: 700; margin: 0; }
.h2 { font-size: 22px; line-height: 1.22; letter-spacing: -.022em; font-weight: 700; margin: 0; }
.h3 { font-size: 17px; line-height: 1.3; letter-spacing: -.012em; font-weight: 650; margin: 0; }
.body { font-size: 15px; line-height: 1.55; margin: 0; }
.small { font-size: 13px; line-height: 1.5; margin: 0; }
.tiny { font-size: 11.5px; line-height: 1.45; margin: 0; }
.muted { color: rgba(226,244,232,.66); }
.muted-2 { color: rgba(226,244,232,.50); }
.strong { font-weight: 650; }
.eyebrow {
  font-size: 10.5px;
  font-weight: 700;
  letter-spacing: .13em;
  text-transform: uppercase;
  color: var(--muted-2);
  margin: 0;
}
.mono, .num { font-variant-numeric: tabular-nums; font-feature-settings: 'tnum' 1; }
.mono { font-family: ui-monospace, 'SF Mono', 'Roboto Mono', Menlo, monospace; }
.center { text-align: center; }
.nowrap { white-space: nowrap; }
.break { word-break: break-all; }

.row { display: flex; align-items: center; gap: 12px; }
.row--between { justify-content: space-between; }
.row--top { align-items: flex-start; }
.col { display: flex; flex-direction: column; }
.flex1 { flex: 1; min-width: 0; }
.wrap { flex-wrap: wrap; }
.gap-4 { gap: 4px; } .gap-6 { gap: 6px; } .gap-8 { gap: 8px; }
.gap-10 { gap: 10px; } .gap-12 { gap: 12px; } .gap-16 { gap: 16px; } .gap-20 { gap: 20px; }
.mt-4 { margin-top: 4px; } .mt-8 { margin-top: 8px; } .mt-12 { margin-top: 12px; }
.mt-16 { margin-top: 16px; } .mt-20 { margin-top: 20px; } .mt-24 { margin-top: 24px; }
.mt-32 { margin-top: 32px; } .mt-auto { margin-top: auto; }

/* ── Top bar ────────────────────────────────────────────────────────────── */
.topbar { display: flex; align-items: center; gap: 12px; min-height: 44px; margin-bottom: 20px; }
.topbar-title { font-size: 16px; font-weight: 650; letter-spacing: -.01em; }
.icon-btn {
  width: 42px; height: 42px; border-radius: 14px;
  border: 1px solid rgba(255,255,255,.14); background: rgba(255,255,255,.08);
  display: flex; align-items: center; justify-content: center;
  color: #F2F7F3; flex: none;
  box-shadow: inset 0 1px 0 rgba(255,255,255,.08);
  backdrop-filter: blur(10px); -webkit-backdrop-filter: blur(10px);
  transition: transform .12s ease, background .12s ease, border-color .12s ease;
}
.icon-btn:active { transform: scale(.95); background: rgba(255,255,255,.14); }
.icon-btn--ghost { border-color: transparent; background: transparent; }
.icon-btn--dark { background: rgba(255,255,255,.08); border-color: rgba(255,255,255,.14); color: #fff; }

/* ── Cards ──────────────────────────────────────────────────────────────── */
.card {
  background: linear-gradient(180deg, rgba(255,255,255,.10) 0%, rgba(255,255,255,.05) 100%);
  border: 1px solid rgba(255,255,255,.12);
  border-radius: var(--radius);
  padding: 18px;
  box-shadow: var(--shadow-card);
  color: #F2F7F3;
  backdrop-filter: blur(18px) saturate(120%);
  -webkit-backdrop-filter: blur(18px) saturate(120%);
}
.card--flat { box-shadow: inset 0 1px 0 rgba(255,255,255,.08); background: rgba(255,255,255,.05); }
.card--tight { padding: 12px; }
.card--pad-lg { padding: 22px; }
.section { margin-top: 28px; }
.section-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 12px; }
.section-title { font-size: 15px; font-weight: 650; letter-spacing: -.01em; color:#F2F7F3; }
.link { font-size: 13px; font-weight: 600; color: #7AE7A8; }
.divider { height: 1px; background: rgba(255,255,255,.10); border: 0; margin: 14px 0; }

/* ── Balance card ───────────────────────────────────────────────────────── */
.balance-card {
  position: relative;
  border-radius: 28px;
  background:
    linear-gradient(135deg, rgba(90,255,160,.22) 0%, rgba(255,255,255,.06) 30%, rgba(255,255,255,.03) 100%),
    linear-gradient(180deg, rgba(20,58,40,.75) 0%, rgba(10,28,20,.78) 100%);
  color: #F4FAF6;
  padding: 22px;
  overflow: hidden;
  border: 1px solid rgba(150,255,200,.18);
  box-shadow: 0 30px 60px -30px rgba(0,0,0,.75), inset 0 1px 0 rgba(255,255,255,.22);
  backdrop-filter: blur(22px) saturate(130%);
  -webkit-backdrop-filter: blur(22px) saturate(130%);
}
.balance-card::before {
  content: "";
  position: absolute; top: -40%; left: -10%; width: 70%; height: 120%;
  background: linear-gradient(115deg, rgba(255,255,255,.16), rgba(255,255,255,0) 55%);
  transform: skewX(-12deg);
  pointer-events: none;
}
.balance-card::after {
  content: "";
  position: absolute; inset: auto -20% -45% auto;
  width: 260px; height: 260px; border-radius: 50%;
  background: radial-gradient(circle, rgba(43,234,122,.22), transparent 65%);
  pointer-events: none;
}
.balance-label { font-size: 10.5px; letter-spacing: .14em; text-transform: uppercase; color: rgba(226,244,232,.62); font-weight: 600; }
.balance-value { font-size: 34px; font-weight: 700; letter-spacing: -.03em; font-variant-numeric: tabular-nums; line-height: 1.1; }
.balance-sub { font-size: 11.5px; color: rgba(226,244,232,.55); }
.balance-actions { display: flex; gap: 8px; margin-top: 18px; position: relative; z-index: 1; }

/* ── Buttons ────────────────────────────────────────────────────────────── */
.btn {
  appearance: none; border: 0; border-radius: 16px;
  padding: 0 18px; height: 54px;
  font-size: 15px; font-weight: 650; letter-spacing: -.01em;
  display: inline-flex; align-items: center; justify-content: center; gap: 8px;
  background: rgba(255,255,255,.10); color: #fff;
  transition: transform .14s ease, opacity .14s ease, background .14s ease, box-shadow .14s ease;
  width: 100%;
}
.btn:active { transform: scale(.985); }
.btn:disabled { opacity: .45; }
.btn--primary {
  background: linear-gradient(180deg, #39F08A 0%, #16C965 100%);
  color: #052412;
  box-shadow: 0 14px 28px -16px rgba(43,234,122,.85), inset 0 1px 0 rgba(255,255,255,.45);
}
.btn--secondary { background: rgba(255,255,255,.08); color: #F2F7F3; border: 1px solid rgba(255,255,255,.14); backdrop-filter: blur(10px); -webkit-backdrop-filter: blur(10px); }
.btn--ghost { background: transparent; color: #EAF6EF; }
.btn--danger { background: linear-gradient(180deg,#FF7A7A,#E04A4A); color: #fff; }
.btn--dark { background: rgba(255,255,255,.10); color: #fff; border: 1px solid rgba(255,255,255,.16); backdrop-filter: blur(10px); }
.btn--sm { height: 42px; font-size: 13.5px; padding: 0 14px; border-radius: 12px; }
.btn--pill { border-radius: 999px; }
.btn--auto { width: auto; }
.btn-row { display: flex; gap: 10px; }
.text-btn { background: none; border: 0; padding: 0; color: var(--green-deep); font-size: 13px; font-weight: 650; }

/* ── Chips, badges ──────────────────────────────────────────────────────── */
.chip {
  display: inline-flex; align-items: center; gap: 6px;
  height: 34px; padding: 0 13px; border-radius: 999px;
  background: rgba(255,255,255,.06); border: 1px solid rgba(255,255,255,.14);
  font-size: 12.5px; font-weight: 600; color: rgba(226,244,232,.72);
  white-space: nowrap;
}
.chip--active { background: #00BE53; border-color: #00BE53; color: #04210F; }
.badge {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 3px 8px; border-radius: 6px;
  font-size: 10.5px; font-weight: 700; letter-spacing: .04em; text-transform: uppercase;
  background: rgba(0,208,90,.12); color: var(--green-deep);
}
.badge--neutral { background: rgba(255,255,255,.10); color: rgba(226,244,232,.78); }
.badge--warn { background: var(--amber-soft); color: var(--amber); }
.badge--danger { background: var(--danger-soft); color: var(--danger); }
.badge--dark { background: rgba(255,255,255,.12); color: #EAF7EF; }
.dot { width: 6px; height: 6px; border-radius: 50%; background: var(--green); }

/* ── Fields ─────────────────────────────────────────────────────────────── */
.field { display: flex; flex-direction: column; gap: 7px; }
.field-label { font-size: 12px; font-weight: 600; color: rgba(226,244,232,.72); letter-spacing: .01em; }
.input, .select {
  width: 100%; height: 56px; padding: 0 16px;
  background: rgba(255,255,255,.06); color: #F2F7F3;
  border: 1px solid rgba(255,255,255,.14); border-radius: 16px;
  font-size: 15.5px; outline: none;
  backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px);
  box-shadow: inset 0 1px 0 rgba(255,255,255,.06);
  transition: border-color .15s ease, box-shadow .15s ease, background .15s ease;
}
.input::placeholder { color: rgba(226,244,232,.34); }
.input:focus, .select:focus { border-color: var(--green-600); box-shadow: 0 0 0 3px rgba(0,208,90,.14); }
.input--error { border-color: #E2A5A1; }
.input--mono { font-family: ui-monospace, 'SF Mono', 'Roboto Mono', monospace; letter-spacing: .01em; }
.field-hint { font-size: 11.5px; color: var(--muted-2); }
.field-error { font-size: 12px; color: var(--danger); font-weight: 500; }
.field-ok { font-size: 12px; color: var(--green-deep); font-weight: 500; }

/* Dark screen form controls */
.screen--dark .field-label { color: rgba(226,244,232,.72); }
.screen--dark .field-hint { color: rgba(226,244,232,.48); }
.screen--dark .field-error { color: #FF9B92; }
.screen--dark .input, .screen--dark .select, .screen--dark .textarea {
  background: rgba(255,255,255,.06);
  color: #F2F7F3;
  border-color: rgba(255,255,255,.16);
}
.screen--dark .input::placeholder { color: rgba(226,244,232,.34); }
.screen--dark .input:focus, .screen--dark .select:focus, .screen--dark .textarea:focus {
  border-color: #00D05A;
  box-shadow: 0 0 0 3px rgba(0,208,90,.18);
}
.screen--dark .affix { color: #7AE7A8; }
.screen--dark .topbar-title { color: #F2F7F3; }
.screen--dark .muted { color: rgba(226,244,232,.66); }
.screen--dark .h2, .screen--dark .h3, .screen--dark .body, .screen--dark .small, .screen--dark .tiny { color: inherit; }
.screen--dark .text-btn { color: #7AE7A8; }
.screen--dark .card { background: rgba(255,255,255,.06); border-color: rgba(255,255,255,.12); box-shadow: none; }
.screen--dark .card .tiny, .screen--dark .card .small { color: rgba(226,244,232,.72); }
.screen--dark .otp-input {
  background: rgba(255,255,255,.06); color: #F2F7F3; border-color: rgba(255,255,255,.16);
}
.screen--dark .otp-input:focus { border-color: #00D05A; box-shadow: 0 0 0 3px rgba(0,208,90,.18); }
.screen--dark .notice { background: rgba(255,255,255,.07); border-color: rgba(255,255,255,.12); color: rgba(242,247,243,.9); }
.screen--dark .notice--warn { background: rgba(178,122,22,.16); border-color: rgba(255,201,92,.22); color: #FFE3A3; }
.screen--dark .notice--danger { background: rgba(198,58,58,.16); border-color: rgba(255,155,146,.2); color: #FFCBC6; }
.input-affix { position: relative; }
.input-affix .input { padding-right: 54px; }
.affix {
  position: absolute; right: 10px; top: 50%; transform: translateY(-50%);
  background: none; border: 0; color: var(--green-deep); font-size: 12.5px; font-weight: 650;
  padding: 8px;
}
.textarea { min-height: 88px; padding: 14px 15px; height: auto; resize: none; line-height: 1.5; }

/* OTP */
.otp-input {
  width: 100%; height: 62px; text-align: center;
  font-size: 26px; font-weight: 700; letter-spacing: .55em; text-indent: .55em;
  font-variant-numeric: tabular-nums;
  background: rgba(255,255,255,.06); color:#F2F7F3; border: 1px solid rgba(255,255,255,.16); border-radius: 14px;
  outline: none;
}
.otp-input:focus { border-color: var(--green-600); box-shadow: 0 0 0 3px rgba(0,208,90,.14); }

/* ── PIN ────────────────────────────────────────────────────────────────── */
.pin-dots { display: flex; justify-content: center; gap: 14px; padding: 10px 0; }
.pin-dot {
  width: 15px; height: 15px; border-radius: 50%;
  border: 1.5px solid var(--line-strong); background: transparent;
  transition: transform .12s ease, background .12s ease, border-color .12s ease;
}
.pin-dot--filled { background: var(--ink); border-color: var(--ink); transform: scale(1.06); }
.pin-dot--error { background: var(--danger); border-color: var(--danger); }
.pin-dots--dark .pin-dot { border-color: rgba(255,255,255,.35); }
.pin-dots--dark .pin-dot--filled { background: var(--green); border-color: var(--green); }

.keypad { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
.key {
  height: 62px; border-radius: 16px;
  background: rgba(255,255,255,.07); border: 1px solid rgba(255,255,255,.12);
  font-size: 22px; font-weight: 600; color: #F2F7F3;
  display: flex; align-items: center; justify-content: center;
  font-variant-numeric: tabular-nums;
  transition: transform .1s ease, background .1s ease;
  user-select: none;
}
.key:active { transform: scale(.96); background: rgba(255,255,255,.14); }
.key--muted { background: transparent; border-color: transparent; color: var(--muted); font-size: 15px; font-weight: 600; }
.key--dark { background: rgba(255,255,255,.07); border-color: rgba(255,255,255,.10); color: #fff; }
.key--dark:active { background: rgba(255,255,255,.14); }

/* ── Amount entry ───────────────────────────────────────────────────────── */
.amount-hero { text-align: center; padding: 12px 0 4px; }
.amount-display {
  font-size: 44px; font-weight: 700; letter-spacing: -.035em;
  font-variant-numeric: tabular-nums; line-height: 1.1;
}
.amount-display--muted { color: var(--muted-2); }
.amount-caption { font-size: 12.5px; color: var(--muted); margin-top: 6px; }
.amount-row { display: flex; align-items: center; justify-content: center; gap: 8px; }
.amount-symbol { font-size: 24px; font-weight: 600; color: var(--muted); }

/* ── Asset tiles & rows ─────────────────────────────────────────────────── */
.asset-tile {
  width: 42px; height: 42px; border-radius: 13px; flex: none;
  display: flex; align-items: center; justify-content: center;
  overflow: hidden;
}
.asset-tile--sm { width: 34px; height: 34px; border-radius: 11px; }
.asset-tile--lg { width: 56px; height: 56px; border-radius: 17px; }
.list-row {
  display: flex; align-items: center; gap: 12px;
  padding: 13px 2px;
  border-bottom: 1px solid rgba(255,255,255,.08);
  width: 100%; background: none; border-left: 0; border-right: 0; border-top: 0;
  text-align: left;
  color: #F2F7F3;
}
.list-row:last-child { border-bottom: 0; }
.list-row:active { background: rgba(255,255,255,.06); }
.list-title { font-size: 14.5px; font-weight: 600; letter-spacing: -.008em; color: #F2F7F3; }
.list-sub { font-size: 12px; color: rgba(226,244,232,.62); margin-top: 2px; }
.amount-pos { color: #5EEA9A; font-weight: 650; font-variant-numeric: tabular-nums; }
.amount-neg { color: #F2F7F3; font-weight: 650; font-variant-numeric: tabular-nums; }
.chev { color: #B9C6BD; flex: none; }

/* ── Horizontal strips ──────────────────────────────────────────────────── */
.notif-dot { width: 8px; height: 8px; border-radius: 50%; background: #00E676; flex: none; margin-top: 6px; box-shadow: 0 0 0 3px rgba(0, 190, 83, .16); }
.bell-wrap { position: relative; display: flex; }
.bell-badge { position: absolute; top: -3px; right: -3px; min-width: 16px; height: 16px; padding: 0 4px; border-radius: 999px; background: #00BE53; color: #04210F; font-size: 9px; font-weight: 700; display: flex; align-items: center; justify-content: center; border: 2px solid #07110D; line-height: 1; }
.hstrip {
  display: flex; gap: 10px; overflow-x: auto;
  padding: 2px 20px 2px; margin: 0 -20px;
  scrollbar-width: none;
}
.hstrip::-webkit-scrollbar { display: none; }
.mini-card {
  min-width: 168px; flex: none;
  background: rgba(255,255,255,.06); border: 1px solid rgba(255,255,255,.10);
  border-radius: 15px; padding: 13px; color:#F2F7F3;
}

/* ── Tab bar ────────────────────────────────────────────────────────────── */
.tabbar {
  position: fixed; bottom: 10px; left: 12px; right: 12px; z-index: 40;
  max-width: 496px; margin: 0 auto;
  padding: 10px 10px calc(10px + env(safe-area-inset-bottom));
  background: rgba(18,38,28,.62);
  backdrop-filter: saturate(140%) blur(24px);
  -webkit-backdrop-filter: saturate(140%) blur(24px);
  border: 1px solid rgba(255,255,255,.12);
  border-radius: 24px;
  box-shadow: 0 18px 40px -20px rgba(0,0,0,.75), inset 0 1px 0 rgba(255,255,255,.14);
  display: flex; justify-content: space-around;
}
.tab {
  flex: 1; display: flex; flex-direction: column; align-items: center; gap: 4px;
  padding: 8px 0; background: none; border: 0; color: rgba(226,244,232,.52);
  font-size: 10.5px; font-weight: 600; letter-spacing: .01em;
}
.tab--active { color: #F2F7F3; }
.tab-ic { display:flex; align-items:center; justify-content:center; width:34px; height:34px; border-radius:12px; }
.tab--active .tab-ic { background: rgba(43,234,122,.14); color: #7AF0A9; box-shadow: inset 0 1px 0 rgba(255,255,255,.10); }
.tab-dot { width: 4px; height: 4px; border-radius: 50%; background: transparent; }
.tab--active .tab-dot { background: var(--green); }

/* ── Sheets & overlays ──────────────────────────────────────────────────── */
/* Sheets must clear the fixed tab bar (z-index 40). `.screen` no longer creates
   a stacking context, so this value competes with the tab bar directly. */
.overlay {
  position: fixed; inset: 0; z-index: 80;
  background: rgba(3,10,7,.45);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
  display: flex; align-items: flex-end; justify-content: center;
  animation: fade-in .18s ease;
}
.overlay--center { align-items: center; padding: 24px; }
.sheet {
  width: 100%; max-width: 520px;
  background: linear-gradient(180deg, rgba(34,58,45,.88) 0%, rgba(14,28,21,.94) 100%);
  color:#F2F7F3;
  border-radius: 30px 30px 0 0;
  border: 1px solid rgba(255,255,255,.12);
  border-bottom: 0;
  padding: 10px 20px calc(24px + env(safe-area-inset-bottom));
  box-shadow: var(--shadow-float);
  max-height: 90dvh; overflow-y: auto;
  animation: sheet-up .26s cubic-bezier(.22,.61,.36,1);
  backdrop-filter: blur(24px) saturate(120%);
  -webkit-backdrop-filter: blur(24px) saturate(120%);
}
.sheet--center { border-radius: 22px; max-width: 400px; padding: 24px; }
.sheet-grab { width: 40px; height: 4px; border-radius: 2px; background: var(--line-strong); margin: 0 auto 16px; }
@keyframes sheet-up { from { transform: translateY(14px); opacity: .6; } to { transform: none; opacity: 1; } }
@keyframes fade-in { from { opacity: 0; } to { opacity: 1; } }

.toast {
  position: fixed; top: calc(12px + env(safe-area-inset-top)); left: 50%; transform: translateX(-50%);
  z-index: 90; width: calc(100% - 32px); max-width: 440px;
  display: flex; align-items: flex-start; gap: 10px;
  padding: 13px 15px; border-radius: 14px;
  background: #12251B; color: #F1F8F3;
  box-shadow: var(--shadow-float);
  font-size: 13.5px; line-height: 1.45;
  animation: toast-in .22s cubic-bezier(.22,.61,.36,1);
}
.toast--error { background: #3A1518; }
.toast--success { background: #FFFFFF; color: #0A6A3A; border: 1px solid #0A6A3A; box-shadow: 0 10px 28px rgba(7,45,24,.14); }
@keyframes toast-in { from { opacity: 0; transform: translate(-50%, -8px); } to { opacity: 1; transform: translate(-50%, 0); } }

/* ── Misc UI ────────────────────────────────────────────────────────────── */
.empty {
  text-align: center; padding: 34px 18px;
  border: 1px dashed rgba(255,255,255,.18); border-radius: var(--radius);
  background: rgba(255,255,255,.03);
  color:#F2F7F3;
}
.skeleton {
  background: linear-gradient(90deg, #EDF3EE 25%, #F6FAF7 50%, #EDF3EE 75%);
  background-size: 200% 100%;
  animation: shimmer 1.4s infinite;
  border-radius: 8px;
}
@keyframes shimmer { from { background-position: 200% 0; } to { background-position: -200% 0; } }

.notice {
  display: flex; gap: 10px; padding: 12px 14px;
  border-radius: 13px; font-size: 12.5px; line-height: 1.5;
  background: rgba(255,255,255,.07); color: rgba(242,247,243,.9); border: 1px solid rgba(255,255,255,.12);
}
.notice--warn { background: rgba(178,122,22,.16); border-color: rgba(255,201,92,.22); color: #FFE3A3; }
.notice--danger { background: rgba(198,58,58,.16); border-color: rgba(255,155,146,.2); color: #FFCBC6; }

.qr-wrap {
  background: #fff; border: 1px solid var(--line);
  border-radius: 18px; padding: 14px;
  display: flex; align-items: center; justify-content: center;
}
.qr-wrap svg { width: 100%; height: auto; display: block; }

.copy-pill {
  display: inline-flex; align-items: center; gap: 6px;
  height: 34px; padding: 0 12px; border-radius: 9px;
  background: rgba(0,208,90,.10); border: 1px solid rgba(0,208,90,.22);
  font-size: 12px; font-weight: 650; color: #7AE7A8;
}

.brand {
  display: flex; align-items: center; gap: 10px;
  font-size: 17px; font-weight: 700; letter-spacing: -.02em;
  color: inherit;
}
.brand-mark {
  width: 34px; height: 34px; border-radius: 10px;
  background: var(--green); color: #04210F;
  display: flex; align-items: center; justify-content: center;
  font-weight: 800; font-size: 16px; letter-spacing: -.04em;
}
.brand-mark--dark { background: #0C2418; color: var(--green); }

.avatar {
  width: 40px; height: 40px; border-radius: 50%;
  background: #E8F3EC; color: var(--green-deep);
  display: flex; align-items: center; justify-content: center;
  font-size: 13px; font-weight: 700; letter-spacing: .01em; flex: none;
}
.avatar--dark { background: rgba(255,255,255,.10); color: #EAF7EF; }

.stack-sm > * + * { margin-top: 8px; }
.stack > * + * { margin-top: 14px; }
.stack-lg > * + * { margin-top: 22px; }

.welcome {
  min-height: 100dvh;
  background:
    radial-gradient(120% 90% at 80% -10%, rgba(0,208,90,.26), transparent 55%),
    linear-gradient(180deg, #16261D 0%, #0C1A13 62%, #08120D 100%);
  color: #F2F8F4;
  padding: calc(22px + env(safe-area-inset-top)) 24px calc(28px + env(safe-area-inset-bottom));
  display: flex; flex-direction: column;
}
.welcome-hero {
  margin: auto 0; padding: 20px 0 24px;
}
.welcome-headline {
  font-size: 36px; line-height: 1.08; letter-spacing: -.035em; font-weight: 700;
  margin: 0;
}
.welcome-headline em { font-style: normal; color: var(--green); }
.welcome-sub { color: rgba(226,244,232,.66); font-size: 14.5px; line-height: 1.6; margin-top: 14px; }
.trust-row { display: flex; gap: 16px; margin-top: 26px; flex-wrap: wrap; }
.trust-item { display: flex; align-items: center; gap: 7px; font-size: 11.5px; color: rgba(226,244,232,.55); }

.tile-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 9px; }
.tile {
  background: rgba(255,255,255,.06); border: 1px solid rgba(255,255,255,.12);
  border-radius: 14px; padding: 11px 9px;
  display: flex; flex-direction: column; align-items: center; gap: 7px;
  font-size: 11.5px; font-weight: 600; color: #F2F7F3;
  text-align: center;
}
.tile--active { border-color: var(--green-600); box-shadow: 0 0 0 2px rgba(0,208,90,.15) inset; }
.tile--disabled { opacity: .45; }

.step-dots { display: flex; gap: 6px; }
.step-dot { width: 22px; height: 4px; border-radius: 2px; background: var(--line-strong); }
.step-dot--done { background: var(--green); }

.kv { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding: 9px 0; font-size: 13.5px; }
.kv-key { color: rgba(226,244,232,.62); }
.kv-val { font-weight: 600; text-align: right; color: #F2F7F3; }

.success-burst {
  width: 76px; height: 76px; border-radius: 50%;
  background: rgba(0,208,90,.12); color: var(--green-deep);
  display: flex; align-items: center; justify-content: center;
  margin: 0 auto 18px;
}
.scan-frame {
  position: relative; width: 240px; height: 240px; margin: 0 auto;
  border-radius: 22px; overflow: hidden; background: #08120D;
}
.scan-video { width: 100%; height: 100%; object-fit: cover; }
.scan-corners::before, .scan-corners::after {
  content: ""; position: absolute; width: 34px; height: 34px;
  border: 2.5px solid var(--green);
}
.scan-corners::before { top: 12px; left: 12px; border-right: 0; border-bottom: 0; border-radius: 10px 0 0 0; }
.scan-corners::after { bottom: 12px; right: 12px; border-left: 0; border-top: 0; border-radius: 0 0 10px 0; }

.safe-bottom { height: 8px; }
.tnum { font-variant-numeric: tabular-nums; }

/* Splash */
.splash {
  position: fixed; inset: 0; z-index: 120;
  /* Matches the artwork's own backdrop so `contain` bands are invisible. */
  background: #0A0D12;
  display: flex; align-items: center; justify-content: center;
  overflow: hidden;
}
.splash-image {
  width: 100%; height: 100%; object-fit: contain; object-position: center;
  display: block;
}
.splash-overlay {
  position: relative; z-index: 2; width: 100%; min-height: 100%;
  display: flex; flex-direction: column; justify-content: flex-end;
  padding: 28px 24px calc(34px + env(safe-area-inset-bottom));
  background: linear-gradient(180deg, rgba(5,14,10,.10) 0%, rgba(5,14,10,.20) 35%, rgba(5,14,10,.78) 100%);
}
.splash-brand { display:flex; flex-direction:column; gap:6px; }
.splash-name { font-size: 34px; font-weight: 700; letter-spacing: -.03em; color: #F3FAF5; }
.splash-tag { font-size: 13px; color: rgba(226,244,232,.72); letter-spacing: .01em; }

/* ── Bank picker (search lives inside the dropdown) ─────────────────────── */
.bank-select { position: relative; margin-top: 8px; }
.bank-select-trigger {
  width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 10px;
  padding: 15px 16px; border-radius: var(--radius-sm);
  background: rgba(255,255,255,.06); border: 1px solid rgba(255,255,255,.12);
  color: #F2F7F3; font-size: 15px; text-align: left;
}
.bank-pop {
  margin-top: 8px; border-radius: 18px; overflow: hidden;
  background: #0C1912; border: 1px solid rgba(255,255,255,.14);
  box-shadow: var(--shadow-float);
}
.bank-search {
  width: 100%; padding: 13px 14px; border: 0;
  border-bottom: 1px solid rgba(255,255,255,.10);
  border-radius: 0; background: #08130D; color: #F2F7F3; font-size: 14px;
}
.bank-search::placeholder { color: rgba(226,244,232,.42); }
.bank-list { max-height: 264px; overflow-y: auto; overscroll-behavior: contain; }
.bank-item {
  width: 100%; display: flex; align-items: center; gap: 10px;
  padding: 11px 14px; background: none; border: 0;
  border-bottom: 1px solid rgba(255,255,255,.06);
  color: #F2F7F3; text-align: left;
}
.bank-item:last-child { border-bottom: 0; }
.bank-item:active { background: rgba(255,255,255,.06); }
.bank-item--active { background: rgba(43,234,122,.12); }
.bank-item-name { font-size: 14px; font-weight: 600; }
.bank-item-code { font-size: 11.5px; color: rgba(226,244,232,.55); }

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation-duration: .001ms !important; transition-duration: .001ms !important; }
}
"#;
