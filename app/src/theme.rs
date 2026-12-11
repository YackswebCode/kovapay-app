//! KovaPay design tokens and the single stylesheet used by every screen.
//! Light "liquid glass" theme: a soft mint-white canvas, frosted translucent
//! cards and a deep evergreen accent. All text is dark ink on light surfaces.

pub const GREEN: &str = "#12B76A";
pub const GREEN_DEEP: &str = "#0A6A3A";
pub const INK: &str = "#0E1F16";
pub const CHARCOAL: &str = "#10241A";
pub const SURFACE: &str = "#FFFFFF";

pub const THEME_CSS: &str = r#"
:root {
  --green: #12B76A;
  --green-600: #0EA85F;
  --green-700: #0A8C4E;
  --green-deep: #0A6A3A;
  --ink: #0E1F16;
  --charcoal: #10241A;
  --charcoal-soft: #DCEBE2;
  --bg: #F4F8F5;
  --surface: rgba(255,255,255,.74);
  --surface-2: rgba(255,255,255,.55);
  --line: rgba(16,52,36,.09);
  --line-strong: rgba(16,52,36,.16);
  --muted: rgba(14,31,22,.62);
  --muted-2: rgba(14,31,22,.46);
  --danger: #E5484D;
  --danger-soft: rgba(229,72,77,.10);
  --amber: #B7791F;
  --amber-soft: rgba(183,121,31,.12);
  --radius-lg: 26px;
  --radius: 20px;
  --radius-sm: 14px;
  --shadow-card: 0 18px 40px -26px rgba(16,52,36,.28), inset 0 1px 0 rgba(255,255,255,.9);
  --shadow-float: 0 24px 60px -20px rgba(16,52,36,.26), inset 0 1px 0 rgba(255,255,255,.9);
  --font: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
}

*, *::before, *::after { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }

html, body {
  margin: 0;
  padding: 0;
  background: #EEF3EF;
  color: var(--ink);
  font-family: var(--font);
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
  overscroll-behavior-y: none;
}

input, button, textarea, select { font-family: inherit; font-size: inherit; color: inherit; }
button { cursor: pointer; }
a { color: var(--green-deep); text-decoration: none; }

.app {
  position: relative;
  width: 100%;
  max-width: 520px;
  min-height: 100dvh;
  margin: 0 auto;
  background:
    radial-gradient(900px 520px at 100% -8%, rgba(18,183,106,.12), transparent 55%),
    radial-gradient(520px 320px at -8% 18%, rgba(18,183,106,.07), transparent 62%),
    linear-gradient(180deg, #F7FBF8 0%, #F1F7F3 48%, #ECF3EE 100%);
  display: flex;
  flex-direction: column;
  overflow-x: hidden;
}
.app::before {
  content: "";
  position: fixed; top: -140px; right: -90px; width: 340px; height: 340px; border-radius: 50%;
  background: radial-gradient(circle at 30% 30%, rgba(18,183,106,.14), rgba(18,183,106,0) 68%);
  filter: blur(12px); pointer-events: none; z-index: 0;
}
.app::after {
  content: "";
  position: fixed; bottom: 16%; left: -110px; width: 280px; height: 280px; border-radius: 50%;
  background: radial-gradient(circle at 40% 40%, rgba(18,183,106,.06), rgba(18,183,106,0) 70%);
  filter: blur(8px); pointer-events: none; z-index: 0;
}

.screen {
  position: relative;
  flex: 1;
  display: flex;
  flex-direction: column;
  padding: calc(16px + env(safe-area-inset-top)) 20px calc(124px + env(safe-area-inset-bottom));
  animation: screen-in .32s cubic-bezier(.2,.8,.2,1);
  background: transparent;
  color: var(--ink);
}
.screen--flush { padding-left: 0; padding-right: 0; }
.screen--pad-none { padding-top: 0; }
.screen--dark {
  background: transparent;
  color: var(--ink);
}

@keyframes screen-in {
  from { opacity: 0; transform: translateY(6px); }
  to { opacity: 1; transform: none; }
}

/* ── Typography ─────────────────────────────────────────────────────────── */
.h1 { font-size: 30px; line-height: 1.14; letter-spacing: -.028em; font-weight: 700; margin: 0; color: var(--ink); }
.h2 { font-size: 22px; line-height: 1.22; letter-spacing: -.022em; font-weight: 700; margin: 0; color: var(--ink); }
.h3 { font-size: 17px; line-height: 1.3; letter-spacing: -.012em; font-weight: 650; margin: 0; color: var(--ink); }
.body { font-size: 15px; line-height: 1.55; margin: 0; }
.small { font-size: 13px; line-height: 1.5; margin: 0; }
.tiny { font-size: 11.5px; line-height: 1.45; margin: 0; }
.muted { color: var(--muted); }
.muted-2 { color: var(--muted-2); }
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
.topbar-title { font-size: 16px; font-weight: 650; letter-spacing: -.01em; color: var(--ink); }
.icon-btn {
  width: 42px; height: 42px; border-radius: 14px;
  border: 1px solid rgba(255,255,255,.85); background: rgba(255,255,255,.66);
  display: flex; align-items: center; justify-content: center;
  color: var(--ink); flex: none;
  box-shadow: 0 6px 18px -12px rgba(16,52,36,.35), inset 0 1px 0 rgba(255,255,255,.9);
  backdrop-filter: blur(14px) saturate(160%); -webkit-backdrop-filter: blur(14px) saturate(160%);
  transition: transform .12s ease, background .12s ease, border-color .12s ease;
}
.icon-btn:active { transform: scale(.95); background: rgba(255,255,255,.92); }
.icon-btn--ghost { border-color: transparent; background: transparent; box-shadow: none; }
.icon-btn--dark { background: rgba(255,255,255,.22); border-color: rgba(255,255,255,.35); color: #FFFFFF; box-shadow: inset 0 1px 0 rgba(255,255,255,.35); }

/* ── Cards ──────────────────────────────────────────────────────────────── */
.card {
  background: linear-gradient(180deg, rgba(255,255,255,.86) 0%, rgba(255,255,255,.66) 100%);
  border: 1px solid rgba(255,255,255,.9);
  border-radius: var(--radius);
  padding: 18px;
  box-shadow: var(--shadow-card);
  color: var(--ink);
  backdrop-filter: blur(22px) saturate(160%);
  -webkit-backdrop-filter: blur(22px) saturate(160%);
}
.card--flat { box-shadow: inset 0 1px 0 rgba(255,255,255,.9); background: rgba(255,255,255,.6); }
.card--tight { padding: 12px; }
.card--pad-lg { padding: 22px; }
.section { margin-top: 28px; }
.section-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 12px; }
.section-title { font-size: 15px; font-weight: 650; letter-spacing: -.01em; color: var(--ink); }
.link { font-size: 13px; font-weight: 600; color: var(--green-deep); }
.divider { height: 1px; background: var(--line); border: 0; margin: 14px 0; }

/* ── Balance card ───────────────────────────────────────────────────────── */
.balance-card {
  position: relative;
  border-radius: 28px;
  background:
    linear-gradient(135deg, rgba(90,255,160,.28) 0%, rgba(255,255,255,.05) 34%, rgba(255,255,255,0) 72%),
    linear-gradient(180deg, #0F7A47 0%, #0A5230 100%);
  color: #F4FAF6;
  padding: 22px;
  overflow: hidden;
  border: 1px solid rgba(150,255,200,.28);
  box-shadow: 0 30px 60px -30px rgba(7,45,24,.55), inset 0 1px 0 rgba(255,255,255,.28);
  backdrop-filter: blur(22px) saturate(130%);
  -webkit-backdrop-filter: blur(22px) saturate(130%);
}
.balance-card::before {
  content: "";
  position: absolute; top: -40%; left: -10%; width: 70%; height: 120%;
  background: linear-gradient(115deg, rgba(255,255,255,.18), rgba(255,255,255,0) 55%);
  transform: skewX(-12deg);
  pointer-events: none;
}
.balance-card::after {
  content: "";
  position: absolute; inset: auto -20% -45% auto;
  width: 260px; height: 260px; border-radius: 50%;
  background: radial-gradient(circle, rgba(43,234,122,.28), transparent 65%);
  pointer-events: none;
}
.balance-label { font-size: 10.5px; letter-spacing: .14em; text-transform: uppercase; color: rgba(240,255,246,.72); font-weight: 600; }
.balance-value { font-size: 34px; font-weight: 700; letter-spacing: -.03em; font-variant-numeric: tabular-nums; line-height: 1.1; color: #FFFFFF; }
.balance-sub { font-size: 11.5px; color: rgba(240,255,246,.62); }
.balance-actions { display: flex; gap: 8px; margin-top: 18px; position: relative; z-index: 1; }

/* ── Buttons ────────────────────────────────────────────────────────────── */
.btn {
  appearance: none; border: 1px solid rgba(255,255,255,.9); border-radius: 16px;
  padding: 0 18px; height: 54px;
  font-size: 15px; font-weight: 650; letter-spacing: -.01em;
  display: inline-flex; align-items: center; justify-content: center; gap: 8px;
  background: rgba(255,255,255,.72); color: var(--ink);
  box-shadow: 0 10px 24px -18px rgba(16,52,36,.4), inset 0 1px 0 rgba(255,255,255,.9);
  backdrop-filter: blur(14px) saturate(150%); -webkit-backdrop-filter: blur(14px) saturate(150%);
  transition: transform .14s ease, opacity .14s ease, background .14s ease, box-shadow .14s ease;
  width: 100%;
}
.btn:active { transform: scale(.985); }
.btn:disabled { opacity: .45; }
.btn--primary {
  background: linear-gradient(180deg, #1EDB84 0%, #0EA85F 100%);
  color: #FFFFFF;
  border-color: rgba(255,255,255,.35);
  box-shadow: 0 16px 30px -16px rgba(18,183,106,.75), inset 0 1px 0 rgba(255,255,255,.4);
}
.btn--secondary { background: rgba(255,255,255,.72); color: var(--ink); border: 1px solid rgba(255,255,255,.9); }
.btn--ghost { background: transparent; color: var(--ink); border-color: transparent; box-shadow: none; }
.btn--danger { background: linear-gradient(180deg,#F2686C,#DC3B40); color: #fff; border-color: rgba(255,255,255,.3); }
.btn--dark { background: rgba(255,255,255,.2); color: #FFFFFF; border: 1px solid rgba(255,255,255,.32); box-shadow: inset 0 1px 0 rgba(255,255,255,.28); }
.btn--sm { height: 42px; font-size: 13.5px; padding: 0 14px; border-radius: 12px; }
.btn--pill { border-radius: 999px; }
.btn--auto { width: auto; }
.btn-row { display: flex; gap: 10px; }
.text-btn { background: none; border: 0; padding: 0; color: var(--green-deep); font-size: 13px; font-weight: 650; }

/* ── Chips, badges ──────────────────────────────────────────────────────── */
.chip {
  display: inline-flex; align-items: center; gap: 6px;
  height: 34px; padding: 0 13px; border-radius: 999px;
  background: rgba(255,255,255,.7); border: 1px solid rgba(255,255,255,.9);
  box-shadow: 0 4px 14px -10px rgba(16,52,36,.35);
  font-size: 12.5px; font-weight: 600; color: var(--muted);
  white-space: nowrap;
}
.chip--active { background: var(--green); border-color: var(--green); color: #FFFFFF; box-shadow: 0 8px 18px -10px rgba(18,183,106,.7); }
.badge {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 3px 8px; border-radius: 6px;
  font-size: 10.5px; font-weight: 700; letter-spacing: .04em; text-transform: uppercase;
  background: rgba(18,183,106,.12); color: var(--green-deep);
}
.badge--neutral { background: rgba(16,52,36,.07); color: var(--muted); }
.badge--warn { background: var(--amber-soft); color: var(--amber); }
.badge--danger { background: var(--danger-soft); color: var(--danger); }
.badge--dark { background: rgba(255,255,255,.18); color: #FFFFFF; }
.dot { width: 6px; height: 6px; border-radius: 50%; background: var(--green); }

/* ── Fields ─────────────────────────────────────────────────────────────── */
.field { display: flex; flex-direction: column; gap: 7px; }
.field-label { font-size: 12px; font-weight: 600; color: var(--muted); letter-spacing: .01em; }
.input, .select {
  width: 100%; height: 56px; padding: 0 16px;
  background: rgba(255,255,255,.78); color: var(--ink);
  border: 1px solid rgba(255,255,255,.95); border-radius: 16px;
  font-size: 15.5px; outline: none;
  backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px);
  box-shadow: 0 8px 20px -16px rgba(16,52,36,.4), inset 0 1px 0 rgba(255,255,255,.9);
  transition: border-color .15s ease, box-shadow .15s ease, background .15s ease;
}
.input::placeholder { color: var(--muted-2); }
.input:focus, .select:focus { border-color: var(--green-600); box-shadow: 0 0 0 3px rgba(18,183,106,.16), inset 0 1px 0 rgba(255,255,255,.9); }
.input--error { border-color: #E2A5A1; }
.input--mono { font-family: ui-monospace, 'SF Mono', 'Roboto Mono', monospace; letter-spacing: .01em; }
.field-hint { font-size: 11.5px; color: var(--muted-2); }
.field-error { font-size: 12px; color: var(--danger); font-weight: 500; }
.field-ok { font-size: 12px; color: var(--green-deep); font-weight: 500; }

/* Light form controls (screen--dark now maps to the light theme) */
.screen--dark .field-label { color: var(--muted); }
.screen--dark .field-hint { color: var(--muted-2); }
.screen--dark .field-error { color: var(--danger); }
.screen--dark .input, .screen--dark .select, .screen--dark .textarea {
  background: rgba(255,255,255,.78);
  color: var(--ink);
  border-color: rgba(255,255,255,.95);
}
.screen--dark .input::placeholder { color: var(--muted-2); }
.screen--dark .input:focus, .screen--dark .select:focus, .screen--dark .textarea:focus {
  border-color: var(--green-600);
  box-shadow: 0 0 0 3px rgba(18,183,106,.16);
}
.screen--dark .affix { color: var(--green-deep); }
.screen--dark .topbar-title { color: var(--ink); }
.screen--dark .muted { color: var(--muted); }
.screen--dark .h2, .screen--dark .h3, .screen--dark .body, .screen--dark .small, .screen--dark .tiny { color: inherit; }
.screen--dark .text-btn { color: var(--green-deep); }
.screen--dark .card { background: rgba(255,255,255,.78); border-color: rgba(255,255,255,.9); box-shadow: var(--shadow-card); }
.screen--dark .card .tiny, .screen--dark .card .small { color: var(--muted); }
.screen--dark .otp-input {
  background: rgba(255,255,255,.78); color: var(--ink); border-color: rgba(255,255,255,.95);
}
.screen--dark .otp-input:focus { border-color: var(--green-600); box-shadow: 0 0 0 3px rgba(18,183,106,.16); }
.screen--dark .notice { background: rgba(255,255,255,.7); border-color: rgba(255,255,255,.9); color: var(--muted); }
.screen--dark .notice--warn { background: var(--amber-soft); border-color: rgba(183,121,31,.2); color: var(--amber); }
.screen--dark .notice--danger { background: var(--danger-soft); border-color: rgba(229,72,77,.2); color: var(--danger); }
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
  background: rgba(255,255,255,.78); color: var(--ink); border: 1px solid rgba(255,255,255,.95); border-radius: 14px;
  outline: none;
  box-shadow: inset 0 1px 0 rgba(255,255,255,.9);
}
.otp-input:focus { border-color: var(--green-600); box-shadow: 0 0 0 3px rgba(18,183,106,.16); }

/* ── PIN ────────────────────────────────────────────────────────────────── */
.pin-dots { display: flex; justify-content: center; gap: 14px; padding: 10px 0; }
.pin-dot {
  width: 15px; height: 15px; border-radius: 50%;
  border: 1.5px solid var(--line-strong); background: transparent;
  transition: transform .12s ease, background .12s ease, border-color .12s ease;
}
.pin-dot--filled { background: var(--charcoal); border-color: var(--charcoal); transform: scale(1.06); }
.pin-dot--error { background: var(--danger); border-color: var(--danger); }
.pin-dots--dark .pin-dot { border-color: var(--line-strong); }
.pin-dots--dark .pin-dot--filled { background: var(--charcoal); border-color: var(--charcoal); }

.keypad { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
.key {
  height: 62px; border-radius: 16px;
  background: rgba(255,255,255,.72); border: 1px solid rgba(255,255,255,.92);
  font-size: 22px; font-weight: 600; color: var(--ink);
  display: flex; align-items: center; justify-content: center;
  font-variant-numeric: tabular-nums;
  box-shadow: 0 8px 20px -16px rgba(16,52,36,.4), inset 0 1px 0 rgba(255,255,255,.9);
  backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px);
  transition: transform .1s ease, background .1s ease;
  user-select: none;
}
.key:active { transform: scale(.96); background: rgba(255,255,255,.95); }
.key--muted { background: transparent; border-color: transparent; color: var(--muted); font-size: 15px; font-weight: 600; box-shadow: none; }
.key--dark { background: rgba(255,255,255,.72); border-color: rgba(255,255,255,.92); color: var(--ink); }
.key--dark:active { background: rgba(255,255,255,.95); }

/* ── Amount entry ───────────────────────────────────────────────────────── */
.amount-hero { text-align: center; padding: 12px 0 4px; }
.amount-display {
  font-size: 44px; font-weight: 700; letter-spacing: -.035em;
  font-variant-numeric: tabular-nums; line-height: 1.1; color: var(--ink);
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
  border-bottom: 1px solid var(--line);
  width: 100%; background: none; border-left: 0; border-right: 0; border-top: 0;
  text-align: left;
  color: var(--ink);
}
.list-row:last-child { border-bottom: 0; }
.list-row:active { background: rgba(18,183,106,.06); }
.list-title { font-size: 14.5px; font-weight: 600; letter-spacing: -.008em; color: var(--ink); }
.list-sub { font-size: 12px; color: var(--muted); margin-top: 2px; }
.amount-pos { color: var(--green-700); font-weight: 650; font-variant-numeric: tabular-nums; }
.amount-neg { color: var(--ink); font-weight: 650; font-variant-numeric: tabular-nums; }
.chev { color: var(--muted-2); flex: none; }

/* ── Horizontal strips ──────────────────────────────────────────────────── */
.notif-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--green); flex: none; margin-top: 6px; box-shadow: 0 0 0 3px rgba(18,183,106,.16); }
.bell-wrap { position: relative; display: flex; }
.bell-badge { position: absolute; top: -3px; right: -3px; min-width: 16px; height: 16px; padding: 0 4px; border-radius: 999px; background: var(--green); color: #FFFFFF; font-size: 9px; font-weight: 700; display: flex; align-items: center; justify-content: center; border: 2px solid #F4F8F5; line-height: 1; }
.hstrip {
  display: flex; gap: 10px; overflow-x: auto;
  padding: 2px 20px 2px; margin: 0 -20px;
  scrollbar-width: none;
}
.hstrip::-webkit-scrollbar { display: none; }
.mini-card {
  min-width: 168px; flex: none;
  background: rgba(255,255,255,.72); border: 1px solid rgba(255,255,255,.9);
  box-shadow: 0 10px 26px -20px rgba(16,52,36,.4), inset 0 1px 0 rgba(255,255,255,.9);
  backdrop-filter: blur(16px); -webkit-backdrop-filter: blur(16px);
  border-radius: 15px; padding: 13px; color: var(--ink);
}

/* ── Tab bar ────────────────────────────────────────────────────────────── */
.tabbar {
  position: fixed; bottom: 10px; left: 12px; right: 12px; z-index: 40;
  max-width: 496px; margin: 0 auto;
  padding: 10px 10px calc(10px + env(safe-area-inset-bottom));
  background: rgba(255,255,255,.72);
  backdrop-filter: saturate(160%) blur(26px);
  -webkit-backdrop-filter: saturate(160%) blur(26px);
  border: 1px solid rgba(255,255,255,.9);
  border-radius: 24px;
  box-shadow: 0 18px 40px -22px rgba(16,52,36,.32), inset 0 1px 0 rgba(255,255,255,.9);
  display: flex; justify-content: space-around;
}
.tab {
  flex: 1; display: flex; flex-direction: column; align-items: center; gap: 4px;
  padding: 8px 0; background: none; border: 0; color: var(--muted-2);
  font-size: 10.5px; font-weight: 600; letter-spacing: .01em;
}
.tab--active { color: var(--ink); }
.tab-ic { display:flex; align-items:center; justify-content:center; width:34px; height:34px; border-radius:12px; }
.tab--active .tab-ic { background: rgba(18,183,106,.14); color: var(--green-700); box-shadow: inset 0 1px 0 rgba(255,255,255,.7); }
.tab-dot { width: 4px; height: 4px; border-radius: 50%; background: transparent; }
.tab--active .tab-dot { background: var(--green); }

/* ── Sheets & overlays ──────────────────────────────────────────────────── */
/* Sheets must clear the fixed tab bar (z-index 40). `.screen` no longer creates
   a stacking context, so this value competes with the tab bar directly. */
.overlay {
  position: fixed; inset: 0; z-index: 80;
  background: rgba(18,40,28,.28);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
  display: flex; align-items: flex-end; justify-content: center;
  animation: fade-in .18s ease;
}
.overlay--center { align-items: center; padding: 24px; }
.sheet {
  width: 100%; max-width: 520px;
  background: linear-gradient(180deg, rgba(255,255,255,.92) 0%, rgba(255,255,255,.86) 100%);
  color: var(--ink);
  border-radius: 30px 30px 0 0;
  border: 1px solid rgba(255,255,255,.95);
  border-bottom: 0;
  padding: 10px 20px calc(24px + env(safe-area-inset-bottom));
  box-shadow: var(--shadow-float);
  max-height: 90dvh; overflow-y: auto;
  animation: sheet-up .26s cubic-bezier(.22,.61,.36,1);
  backdrop-filter: blur(28px) saturate(160%);
  -webkit-backdrop-filter: blur(28px) saturate(160%);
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
  background: rgba(255,255,255,.92); color: var(--ink);
  border: 1px solid rgba(255,255,255,.95);
  box-shadow: var(--shadow-float);
  backdrop-filter: blur(18px); -webkit-backdrop-filter: blur(18px);
  font-size: 13.5px; line-height: 1.45;
  animation: toast-in .22s cubic-bezier(.22,.61,.36,1);
}
.toast--error { background: #FDEEEE; color: var(--danger); border: 1px solid rgba(229,72,77,.24); }
.toast--success { background: #FFFFFF; color: var(--green-deep); border: 1px solid rgba(18,183,106,.4); box-shadow: 0 10px 28px rgba(7,45,24,.14); }
@keyframes toast-in { from { opacity: 0; transform: translate(-50%, -8px); } to { opacity: 1; transform: translate(-50%, 0); } }

/* ── Misc UI ────────────────────────────────────────────────────────────── */
.empty {
  text-align: center; padding: 34px 18px;
  border: 1px dashed var(--line-strong); border-radius: var(--radius);
  background: rgba(255,255,255,.5);
  color: var(--ink);
}
.skeleton {
  background: linear-gradient(90deg, #E7EEE9 25%, #F3F8F4 50%, #E7EEE9 75%);
  background-size: 200% 100%;
  animation: shimmer 1.4s infinite;
  border-radius: 8px;
}
@keyframes shimmer { from { background-position: 200% 0; } to { background-position: -200% 0; } }

.notice {
  display: flex; gap: 10px; padding: 12px 14px;
  border-radius: 13px; font-size: 12.5px; line-height: 1.5;
  background: rgba(255,255,255,.7); color: var(--muted); border: 1px solid rgba(255,255,255,.9);
}
.notice--warn { background: var(--amber-soft); border-color: rgba(183,121,31,.2); color: var(--amber); }
.notice--danger { background: var(--danger-soft); border-color: rgba(229,72,77,.2); color: var(--danger); }

.qr-wrap {
  background: #fff; border: 1px solid var(--line);
  border-radius: 18px; padding: 14px;
  display: flex; align-items: center; justify-content: center;
  box-shadow: 0 16px 40px -28px rgba(16,52,36,.4);
}
.qr-wrap svg { width: 100%; height: auto; display: block; }

.copy-pill {
  display: inline-flex; align-items: center; gap: 6px;
  height: 34px; padding: 0 12px; border-radius: 9px;
  background: rgba(18,183,106,.1); border: 1px solid rgba(18,183,106,.24);
  font-size: 12px; font-weight: 650; color: var(--green-deep);
}

.brand {
  display: flex; align-items: center; gap: 10px;
  font-size: 17px; font-weight: 700; letter-spacing: -.02em;
  color: inherit;
}
.brand-mark {
  width: 34px; height: 34px; border-radius: 10px;
  background: var(--green); color: #FFFFFF;
  display: flex; align-items: center; justify-content: center;
  font-weight: 800; font-size: 16px; letter-spacing: -.04em;
}
.brand-mark--dark { background: #0C2418; color: var(--green); }

.avatar {
  width: 40px; height: 40px; border-radius: 50%;
  background: rgba(18,183,106,.14); color: var(--green-deep);
  display: flex; align-items: center; justify-content: center;
  font-size: 13px; font-weight: 700; letter-spacing: .01em; flex: none;
}
.avatar--dark { background: rgba(18,183,106,.14); color: var(--green-deep); }

.stack-sm > * + * { margin-top: 8px; }
.stack > * + * { margin-top: 14px; }
.stack-lg > * + * { margin-top: 22px; }

.welcome {
  min-height: 100dvh;
  background:
    radial-gradient(120% 90% at 82% -8%, rgba(18,183,106,.16), transparent 55%),
    linear-gradient(180deg, #F7FBF8 0%, #EFF6F1 62%, #E8F1EB 100%);
  color: var(--ink);
  padding: calc(22px + env(safe-area-inset-top)) 24px calc(28px + env(safe-area-inset-bottom));
  display: flex; flex-direction: column;
}
.welcome-hero {
  margin: auto 0; padding: 20px 0 24px;
}
.welcome-headline {
  font-size: 36px; line-height: 1.08; letter-spacing: -.035em; font-weight: 700;
  margin: 0; color: var(--ink);
}
.welcome-headline em { font-style: normal; color: var(--green-700); }
.welcome-sub { color: var(--muted); font-size: 14.5px; line-height: 1.6; margin-top: 14px; }
.trust-row { display: flex; gap: 16px; margin-top: 26px; flex-wrap: wrap; }
.trust-item { display: flex; align-items: center; gap: 7px; font-size: 11.5px; color: var(--muted-2); }

.tile-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 9px; }
.tile {
  background: rgba(255,255,255,.72); border: 1px solid rgba(255,255,255,.92);
  box-shadow: 0 8px 22px -18px rgba(16,52,36,.4), inset 0 1px 0 rgba(255,255,255,.9);
  backdrop-filter: blur(14px); -webkit-backdrop-filter: blur(14px);
  border-radius: 14px; padding: 11px 9px;
  display: flex; flex-direction: column; align-items: center; gap: 7px;
  font-size: 11.5px; font-weight: 600; color: var(--ink);
  text-align: center;
}
.tile--active { border-color: var(--green-600); box-shadow: 0 0 0 2px rgba(18,183,106,.18) inset, 0 8px 22px -18px rgba(16,52,36,.4); }
.tile--disabled { opacity: .45; }

.step-dots { display: flex; gap: 6px; }
.step-dot { width: 22px; height: 4px; border-radius: 2px; background: var(--line-strong); }
.step-dot--done { background: var(--green); }

.kv { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding: 9px 0; font-size: 13.5px; }
.kv-key { color: var(--muted); }
.kv-val { font-weight: 600; text-align: right; color: var(--ink); }

.success-burst {
  width: 76px; height: 76px; border-radius: 50%;
  background: rgba(18,183,106,.14); color: var(--green-deep);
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

/* Splash: the artwork is full-bleed, so cover the screen edge to edge. */
.splash {
  position: fixed; inset: 0; z-index: 120;
  background: #0F7E43;
  display: flex; align-items: center; justify-content: center;
  overflow: hidden;
}
.splash-image {
  width: 100%; height: 100%; object-fit: cover; object-position: center;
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
  background: rgba(255,255,255,.78); border: 1px solid rgba(255,255,255,.95);
  box-shadow: inset 0 1px 0 rgba(255,255,255,.9);
  color: var(--ink); font-size: 15px; text-align: left;
}
.bank-pop {
  margin-top: 8px; border-radius: 18px; overflow: hidden;
  background: rgba(255,255,255,.95); border: 1px solid rgba(255,255,255,.95);
  box-shadow: var(--shadow-float);
  backdrop-filter: blur(20px); -webkit-backdrop-filter: blur(20px);
}
.bank-search {
  width: 100%; padding: 13px 14px; border: 0;
  border-bottom: 1px solid var(--line);
  border-radius: 0; background: rgba(255,255,255,.9); color: var(--ink); font-size: 14px;
}
.bank-search::placeholder { color: var(--muted-2); }
.bank-list { max-height: 264px; overflow-y: auto; overscroll-behavior: contain; }
.bank-item {
  width: 100%; display: flex; align-items: center; gap: 10px;
  padding: 11px 14px; background: none; border: 0;
  border-bottom: 1px solid var(--line);
  color: var(--ink); text-align: left;
}
.bank-item:last-child { border-bottom: 0; }
.bank-item:active { background: rgba(18,183,106,.06); }
.bank-item--active { background: rgba(18,183,106,.12); }
.bank-item-name { font-size: 14px; font-weight: 600; }
.bank-item-code { font-size: 11.5px; color: var(--muted); }

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation-duration: .001ms !important; transition-duration: .001ms !important; }
}
"#;
