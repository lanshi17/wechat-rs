//! 管理后台 HTML 模板

pub const ADMIN_HTML: &str = r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title id="page-title">微信服务管理后台</title>
<style>
  /* ── 设计令牌（测量值，勿按直觉修改） ───────────────────────────────── */
  :root {
    --canvas:    #f3f6f4;
    --surface:   #ffffff;
    --line-100:  #dce6df;
    --line-200:  #d1dfd6;
    --line-300:  #a7bcb0;
    --n-150:     #edf3ef;
    --n-450:     #556a60;
    --n-550:     #475d53;
    --n-700:     #334e42;
    --n-900:     #19362a;
    --n-950:     #112b21;
    --primary:   #096844;
    --primary-soft: #dbeee3;
    --tooltip:   #15382b;
    --success:   #08764a;
    --danger:    #b32622;
    --r-pill:    999px;
    --r-card:    12px;
    --r-panel:   14px;
    --r-deco:    12px;
    --r-tip:     6px;
    --r-field:   10px;
    --shadow:    0 12px 28px rgb(11 12 15 / 0.042);
    --font-sans: Inter, 'PingFang SC', -apple-system, BlinkMacSystemFont, 'Segoe UI',
                 Roboto, 'Helvetica Neue', Arial, 'Noto Sans', sans-serif;
    --font-mono: RobotoMono, ui-monospace, 'SF Mono', SFMono-Regular, Consolas,
                 'Liberation Mono', Menlo, monospace;
  }

  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body { height: 100%; }
  body {
    font: 14px/20px var(--font-sans);
    color: var(--n-950);
    background: var(--canvas);
    letter-spacing: .4px; /* tracking-cn：混排时看起来是设计过的 */
    -webkit-font-smoothing: antialiased;
    text-rendering: optimizeLegibility;
    overflow: hidden;
  }
  button { font: inherit; color: inherit; background: none; border: 0; cursor: pointer; }
  a { color: inherit; text-decoration: none; }
  input, textarea { font: inherit; letter-spacing: inherit; }
  [hidden] { display: none !important; }

  :focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; }

  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after {
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: 0.01ms !important;
      scroll-behavior: auto !important;
    }
  }

  .mono { font-family: var(--font-mono); font-variant-numeric: tabular-nums; letter-spacing: -.24px; }

  /* ── 登录页 ─────────────────────────────────────────────────────── */
  .login-view {
    position: fixed; inset: 0; z-index: 100;
    display: flex; overflow-y: auto; padding: 24px;
    background: var(--canvas);
  }
  body.is-logged-in .login-view { display: none; }
  .login-card { margin: auto; width: 400px; max-width: 100%; background: var(--surface); border: 1px solid var(--line-100); border-radius: var(--r-panel); padding: 32px; box-shadow: var(--shadow); }
  .login-brand { display: flex; align-items: center; gap: 12px; margin-bottom: 28px; }
  .login-brand h1 { font-size: 18px; line-height: 28px; font-weight: 600; letter-spacing: .5px; }
  .login-sub { font-size: 12px; line-height: 16px; color: var(--n-450); }

  .brand-mark {
    width: 36px; height: 36px; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center;
    border-radius: var(--r-deco); background: var(--n-950);
  }
  .brand-mark svg { width: 20px; height: 20px; }

  /* ── 应用骨架 ───────────────────────────────────────────────────── */
  .app { display: none; height: 100vh; height: 100dvh; }
  body.is-logged-in .app { display: flex; }
  .sidebar {
    width: 248px; flex-shrink: 0; background: var(--surface); border-right: 1px solid var(--line-100);
    display: flex; flex-direction: column;
  }
  .sidebar-brand { height: 84px; flex-shrink: 0; display: flex; align-items: center; gap: 12px; padding: 0 24px; border-bottom: 1px solid var(--line-100); }
  .brand-text { display: flex; flex-direction: column; min-width: 0; }
  .brand-name {
    font-size: 14px; line-height: 20px; font-weight: 600; letter-spacing: .4px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .brand-domain {
    font-size: 12px; line-height: 16px; color: var(--n-450);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .sidebar-nav { flex: 1; min-height: 0; overflow-y: auto; padding: 20px; display: flex; flex-direction: column; gap: 4px; }
  .nav-group { margin: 12px 8px 3px; color: var(--n-450); font-size: 12px; font-weight: 600; }
  .nav-row {
    position: relative; display: flex; align-items: center; height: 36px; padding-left: 40px;
    border-radius: var(--r-field); color: var(--n-700); flex: 0 0 auto;
    font-size: 14px; line-height: 20px; letter-spacing: .4px;
    transition: background-color 150ms, font-weight 150ms;
  }
  .nav-row:hover { background: var(--n-150); }
  .nav-row.active { background: var(--primary-soft); color: var(--primary); font-weight: 600; }
  .nav-ico { position: absolute; left: 8px; top: 0; width: 20px; height: 36px; display: flex; align-items: center; justify-content: center; }
  .nav-ico svg { width: 20px; height: 20px; }
  .nav-row > span:last-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sidebar-footer { padding: 16px 24px 24px; border-top: 1px solid var(--line-100); font-size: 12px; line-height: 16px; color: var(--n-450); }

  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; overflow-y: auto; }
  .topbar {
    position: sticky; top: 0; z-index: 500; height: 64px; flex-shrink: 0;
    display: flex; align-items: center; justify-content: flex-end; gap: 16px;
    padding: 0 24px; background: var(--canvas); border-bottom: 1px solid var(--line-100);
  }
  #drawer-toggle { display: none; }
  .topbar-label { margin-right: auto; color: var(--n-550); font-size: 13px; font-weight: 600; }
  .icon-btn {
    width: 44px; height: 44px; border-radius: var(--r-pill);
    display: inline-flex; align-items: center; justify-content: center;
    color: var(--n-700); transition: background-color 150ms;
  }
  .icon-btn:hover { background: var(--n-150); }
  .icon-btn svg { width: 20px; height: 20px; }

  .content { width: 100%; max-width: 1440px; margin: 0 auto; padding: 28px 32px 48px; }
  .page { display: none; }
  .page.active { display: block; }
  .page-head { display: flex; align-items: end; justify-content: space-between; gap: 16px; margin-bottom: 24px; }
  .page-head h1 { font-size: 29px; line-height: 38px; font-weight: 700; }
  .page-head p { margin-top: 4px; color: var(--n-550); }
  .panels { display: flex; flex-direction: column; gap: 12px; }

  /* ── 面板 ───────────────────────────────────────────────────────── */
  .panel { background: var(--surface); border: 1px solid var(--line-100); border-radius: var(--r-panel); padding: 28px; box-shadow: 0 1px 2px rgb(11 12 15 / 0.02); }
  .panel-compact { padding: 16px 24px; }
  .panel-table { padding: 0; }
  .panel-head { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 24px; }
  .panel-head h2 { font-size: 20px; line-height: 30px; font-weight: 600; letter-spacing: .5px; }
  .panel-note { font-size: 14px; line-height: 20px; color: var(--n-550); }
  .panel-note + .panel-note { margin-top: 8px; }
  .panel-note.muted { color: var(--n-450); }
  .panel-actions { margin-top: 16px; display: flex; gap: 12px; align-items: center; flex-wrap: wrap; }

  /* ── 数据卡片 ───────────────────────────────────────────────────── */
  .stat-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
  @media (min-width: 1024px) {
    .stat-grid-4 { grid-template-columns: repeat(4, minmax(0, 1fr)); }
    .stat-grid-3 { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }
  .stat-card {
    border: 1px solid var(--line-100); border-radius: var(--r-card); padding: 24px; background: var(--surface);
  }
  .stat-label { font-size: 12px; line-height: 16px; color: var(--n-450); }
  .stat-value {
    margin-top: 8px; font-variant-numeric: tabular-nums; overflow-wrap: anywhere;
    font-size: 30px; line-height: 36px; font-weight: 650; letter-spacing: -.4px;
  }
  .stat-value--sm { font-size: 18px; line-height: 28px; }
  .stat-sub { margin-top: 4px; font-size: 12px; line-height: 16px; color: var(--n-450); }

  /* ── 按钮：胶囊，主操作 36px，关键入口 40px ─────────────────────── */
  .btn {
    display: inline-flex; align-items: center; justify-content: center; gap: 8px;
    height: 36px; padding: 0 18px; border-radius: var(--r-pill);
    font-size: 13px; line-height: 19px; font-weight: 500; letter-spacing: .4px;
    white-space: nowrap; transition: opacity 150ms, background-color 150ms, border-color 150ms;
  }
  .btn svg { width: 18px; height: 18px; flex-shrink: 0; }
  .btn-primary { background: var(--primary); color: #fff; }
  .btn-primary:hover { opacity: .9; }
  .btn-outline { border: 1px solid var(--line-300); color: var(--n-900); background: var(--surface); }
  .btn-outline:hover { border-color: #c9cfdb; }
  .btn-lg { height: 40px; }
  .btn-block { width: 100%; }
  .btn:disabled { opacity: .5; cursor: not-allowed; }

  /* ── 表单：36px 控件，10px 圆角，错误在字段下方 ─────────────────── */
  .form-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px 24px; }
  .field { display: flex; flex-direction: column; gap: 8px; }
  .field > label { font-size: 14px; line-height: 20px; font-weight: 500; letter-spacing: .4px; }
  .field-hint { font-size: 12px; line-height: 16px; color: var(--n-450); }
  .field-err { font-size: 12px; line-height: 16px; color: var(--danger); }
  .input {
    width: 100%; height: 36px; border: 1px solid var(--line-300); border-radius: var(--r-field);
    background: var(--surface); padding: 0 12px; color: var(--n-950);
    font-size: 14px; line-height: 20px; letter-spacing: .4px;
    transition: border-color 150ms;
  }
  .input::placeholder { color: var(--n-450); }
  .input:focus { border-color: var(--primary); }
  .input[aria-invalid='true'] { border-color: var(--danger); }
  .input.mono { font-family: var(--font-mono); font-variant-numeric: tabular-nums; letter-spacing: -.24px; }
  .input[readonly] { background: var(--n-150); color: var(--n-450); cursor: default; }
  textarea.input { height: auto; min-height: 88px; padding: 10px 12px; resize: vertical; }

  /* ── 状态标签：文字承载含义，圆点只是强化 ───────────────────────── */
  .chip {
    display: inline-flex; align-items: center; gap: 6px; height: 22px; padding: 0 8px;
    border-radius: var(--r-pill); background: var(--n-150); color: var(--n-700);
    font-size: 12px; line-height: 16px; letter-spacing: .4px; white-space: nowrap;
  }
  .chip .dot { width: 6px; height: 6px; flex-shrink: 0; border-radius: 50%; background: currentColor; }
  .chip-ok .dot { background: var(--success); }
  .chip-accent .dot { background: var(--primary); }
  .chip-danger .dot { background: var(--danger); }
  .chip-muted { color: var(--n-450); }

  /* ── 状态消息 ───────────────────────────────────────────────────── */
  .status-msg {
    display: inline-flex; align-items: center; gap: 8px; max-width: 100%;
    background: var(--n-150); border-radius: var(--r-tip); padding: 8px 12px;
    font-size: 12px; line-height: 16px; color: var(--n-700);
  }
  .status-msg .dot { width: 6px; height: 6px; flex-shrink: 0; border-radius: 50%; background: var(--success); }
  .status-msg.err .dot { background: var(--danger); }

  /* ── 快速入门步骤 ───────────────────────────────────────────────── */
  .step-list { display: flex; flex-direction: column; gap: 24px; }
  .step { display: flex; align-items: center; gap: 16px; }
  .step-num {
    width: 40px; height: 40px; flex-shrink: 0; border-radius: 50%; background: var(--n-150);
    color: var(--n-950); font-size: 18px; line-height: 18px; letter-spacing: .5px;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .step-body p { font-size: 14px; line-height: 20px; color: var(--n-550); }
  .code-chip {
    font-family: var(--font-mono); font-size: 12px; line-height: 16px; letter-spacing: -.12px;
    background: var(--n-150); color: var(--n-700); border-radius: var(--r-tip); padding: 2px 6px;
    overflow-wrap: anywhere;
  }

  /* ── 搜索栏 ─────────────────────────────────────────────────────── */
  .search-bar { display: flex; align-items: center; gap: 12px; }
  .search-input { flex: 1; min-width: 0; }

  /* ── 数据表：发丝线承重，等宽数据 ───────────────────────────────── */
  .table-wrap { overflow-x: auto; border-radius: var(--r-panel) var(--r-panel) 0 0; }
  table { width: 100%; border-collapse: collapse; }
  th {
    text-align: left; padding: 12px; white-space: nowrap;
    font-size: 12px; line-height: 16px; font-weight: 500; letter-spacing: .4px;
    color: var(--n-450); background: var(--n-150); border-bottom: 1px solid var(--line-200);
  }
  td { padding: 12px; border-bottom: 1px solid var(--line-100); font-size: 14px; line-height: 20px; vertical-align: middle; }
  tbody tr:hover td { background: var(--n-150); }
  tbody tr:last-child td { border-bottom: none; }
  th:first-child, td:first-child { padding-left: 24px; }
  th:last-child, td:last-child { padding-right: 24px; }
  .ta-right { text-align: right; }
  .cell-muted { color: var(--n-450); }
  .ts-cell {
    font-family: var(--font-mono); font-variant-numeric: tabular-nums;
    font-size: 12px; line-height: 16px; letter-spacing: -.24px; color: var(--n-450); white-space: nowrap;
  }
  .code-cell { font-family: var(--font-mono); font-variant-numeric: tabular-nums; color: var(--n-950); }
  .text-btn { font-size: 14px; line-height: 20px; color: var(--n-700); white-space: nowrap; }
  .text-btn:hover { color: var(--n-950); text-decoration: underline; text-underline-offset: 2px; }

  .state-row td { text-align: center; color: var(--n-450); padding: 32px 24px; }
  .table-state { display: flex; align-items: center; justify-content: center; gap: 12px; flex-wrap: wrap; }
  .skel { display: block; height: 12px; border-radius: var(--r-tip); background: var(--n-150); }

  /* ── 复制 ID ────────────────────────────────────────────────────── */
  .copy-id { display: inline-flex; align-items: center; gap: 6px; position: relative; color: var(--n-450); padding: 2px 0; }
  .copy-id:hover { color: var(--n-700); }
  .copy-id .id-txt {
    font-family: var(--font-mono); font-variant-numeric: tabular-nums;
    font-size: 12px; line-height: 16px; letter-spacing: -.24px; text-align: left;
    max-width: 220px; overflow-wrap: anywhere;
  }
  .copy-id svg { width: 14px; height: 14px; flex-shrink: 0; transition: color 200ms; }
  .copy-id.copied { color: var(--success); }
  .copy-id .tip {
    position: absolute; left: calc(100% + 12px); top: 50%; transform: translateY(-50%);
    background: var(--tooltip); color: #fff; border-radius: var(--r-tip);
    padding: 2px 4px; font-size: 12px; line-height: 16px; letter-spacing: .4px;
    white-space: nowrap; opacity: 0; pointer-events: none; transition: opacity 200ms;
  }
  .copy-id.copied .tip { opacity: 1; }
  .copy-id .tip::after {
    content: ''; position: absolute; right: 100%; top: 50%; transform: translateY(-50%);
    border: 6px solid transparent; border-right-color: var(--tooltip); border-left-width: 0;
  }

  /* ── 分页 ───────────────────────────────────────────────────────── */
  .pagination { display: flex; align-items: center; justify-content: flex-end; gap: 8px; padding: 16px 24px; border-top: 1px solid var(--line-100); }
  .page-info { font-size: 12px; line-height: 16px; color: var(--n-450); white-space: nowrap; }
  .total-info { margin-left: 12px; }

  /* ── 筛选条 ─────────────────────────────────────────────────────── */
  .filter-bar { display: flex; align-items: center; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .filter-label { font-size: 14px; line-height: 20px; color: var(--n-550); overflow-wrap: anywhere; }

  /* ── 验证结果面板：固定高度，切换步骤不回流 ─────────────────────── */
  .result-panel { margin-top: 16px; background: var(--n-150); border-radius: 16px; padding: 16px; max-height: 280px; overflow: auto; }
  .result-pre { font-family: var(--font-mono); font-size: 12px; line-height: 16px; letter-spacing: -.24px; color: var(--n-700); white-space: pre-wrap; overflow-wrap: anywhere; }
  .menu-result { margin-top: 16px; font-size: 13px; line-height: 19px; color: var(--n-550); }
  .menu-result.ok { color: var(--n-700); }
  .menu-result.ok::before { content: '✓ '; color: var(--success); }
  .menu-result.err { color: var(--danger); }
  .menu-result.err::before { content: '✗ '; }

  /* ── 服务信息键值行：0.5px 发丝线 ───────────────────────────────── */
  .kv { display: flex; justify-content: space-between; gap: 16px; padding: 12px 0; border-bottom: 0.5px solid var(--line-300); }
  .kv:last-child { border-bottom: none; }
  .kv .k { font-size: 14px; line-height: 20px; color: var(--n-450); }
  .kv .v { font-family: var(--font-mono); font-size: 12px; line-height: 16px; letter-spacing: -.24px; color: var(--n-950); text-align: right; overflow-wrap: anywhere; }

  .save-bar { display: flex; align-items: center; gap: 16px; flex-wrap: wrap; }

  /* ── Toast：role=status，成功 3s 自动消失，错误需手动关闭 ───────── */
  .toast { position: fixed; right: 24px; bottom: 24px; z-index: 2000; display: flex; flex-direction: column; gap: 8px; pointer-events: none; }
  .toast-item {
    display: flex; align-items: center; gap: 8px; pointer-events: auto;
    background: var(--n-950); color: #fff; border-radius: var(--r-tip); padding: 10px 12px;
    font-size: 13px; line-height: 19px; letter-spacing: .4px;
    opacity: 0; animation: toast-in 150ms forwards;
  }
  @keyframes toast-in { to { opacity: 1; } }
  .toast-item .dot { width: 6px; height: 6px; flex-shrink: 0; border-radius: 50%; background: var(--success); }
  .toast-item.err .dot { background: var(--danger); }
  .toast-x {
    width: 28px; height: 28px; border-radius: var(--r-pill);
    display: inline-flex; align-items: center; justify-content: center; color: rgba(255, 255, 255, .7);
  }
  .toast-x:hover { background: rgba(255, 255, 255, .12); color: #fff; }
  .toast-x svg { width: 14px; height: 14px; }

  .drawer-backdrop {
    position: fixed; inset: 0; z-index: 900; background: rgb(11 12 15 / .4);
    opacity: 0; visibility: hidden; transition: opacity 300ms, visibility 300ms;
  }

  /* ── 响应式：<1024 侧栏变抽屉，顶栏压缩到 64px ──────────────────── */
  @media (max-width: 1023px) {
    body.drawer-open .drawer-backdrop { opacity: 1; visibility: visible; }
    .topbar { height: 64px; padding: 0 16px; }
    #drawer-toggle { display: inline-flex; }
    .sidebar {
      position: fixed; top: 0; bottom: 0; left: 0; z-index: 1000;
      width: min(272px, calc(100vw - 48px));
      transform: translateX(-100%); visibility: hidden;
      transition: transform 300ms, visibility 300ms;
    }
    body.drawer-open .sidebar { transform: none; visibility: visible; }
    .content { padding: 20px 16px 48px; }
    .page-head { align-items: flex-start; flex-direction: column; gap: 4px; }
    .page-head p { text-align: left; }
    .panel:not(.panel-table) { padding: 20px; }
    .form-grid { grid-template-columns: minmax(0, 1fr); }
    .login-card { padding: 24px; }
    .table-wrap th:first-child, .table-wrap td:first-child {
      position: sticky; left: 0; z-index: 1;
      box-shadow: 1px 0 0 var(--line-100);
    }
    .table-wrap td:first-child { background: var(--surface); }
    .copy-id .id-txt { max-width: 140px; }
  }
  @media (max-width: 520px) {
    .search-bar { align-items: stretch; flex-wrap: wrap; }
    .search-input { flex-basis: 100%; }
    .search-bar .btn { flex: 1; }
    .pagination { justify-content: center; flex-wrap: wrap; }
    .total-info { margin-left: 0; flex-basis: 100%; text-align: center; }
  }
  .overview-banner {
    background: #123c2e; color: #f1fff7; border-radius: var(--r-panel); padding: 26px;
    display: flex; align-items: center; justify-content: space-between; gap: 20px; flex-wrap: wrap;
  }
  .overview-banner h2 { font-size: 20px; line-height: 28px; margin-bottom: 5px; }
  .overview-banner p { color: #c7e1d5; }
  .overview-banner .btn { color: var(--primary); }
  .overview-banner a:focus-visible { outline-color: #f1fff7; }
  .overview-layout { display: grid; grid-template-columns: minmax(0, 3fr) minmax(0, 2fr); gap: 12px; }
  .overview-subhead, .monitor-toolbar { display: flex; align-items: center; flex-wrap: wrap; gap: 8px 12px; }
  .overview-subhead { justify-content: space-between; }
  .overview-subhead h2 { font-size: 16px; }
  .workflow-list { list-style: none; }
  .workflow-list li + li { border-top: 1px solid var(--line-100); }
  .workflow-link { display: grid; grid-template-columns: 1fr auto; align-items: center; gap: 12px; padding: 12px 0; }
  .workflow-link strong, .workflow-link small { display: block; }
  .workflow-link small { color: var(--n-450); margin-top: 4px; }
  .workflow-link:hover strong, .workflow-link > span { color: var(--primary); }
  .endpoint { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 12px; }
  .endpoint code { flex: 1 1 15rem; padding: 10px 12px; }
  .section-status { color: var(--n-550); font-size: 13px; }
  .monitor-toolbar select { width: auto; }
  .monitor-events { list-style: none; border-top: 1px solid var(--line-100); margin-top: 12px; }
  .monitor-event { display: grid; grid-template-columns: 9rem 1fr; gap: 4px 12px; padding: 12px 0; border-bottom: 1px solid var(--line-100); }
  .monitor-event p { grid-column: 2; overflow-wrap: anywhere; }
  .monitor-event time, .monitor-event small { color: var(--n-450); font-size: 12px; }
  .chip-warn .dot { background: #936008; }
  @media (max-width: 760px) {
    .overview-layout { grid-template-columns: minmax(0, 1fr); }
    .overview-banner { padding: 20px; }
  }
  @media (max-width: 520px) {
    .stat-card { padding: 14px; }
    .stat-value { font-size: 24px; line-height: 30px; }
    .stat-value--sm { font-size: 16px; line-height: 24px; }
    .monitor-event { grid-template-columns: minmax(0, 1fr); }
    .monitor-event p { grid-column: auto; }
  }
</style>
</head>
<body>

<!-- 登录页 -->
<div class="login-view">
  <div class="login-card">
    <div class="login-brand">
      <span class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 4c4.1 0 7.5 2.7 7.5 6c0 1.9 -1 3.6 -2.7 4.7l.7 3.3l-3.3 -1.7c-.7 .2 -1.4 .3 -2.2 .3c-4.1 0 -7.5 -2.7 -7.5 -6s3.4 -6 7.5 -6z"/>
          <circle cx="9.8" cy="10" r=".9" fill="#ffffff" stroke="none"/>
          <circle cx="14.2" cy="10" r=".9" fill="#ffffff" stroke="none"/>
        </svg>
      </span>
      <div>
        <h1 id="login-title">微信服务管理后台</h1>
        <p class="login-sub mono" id="login-subtitle">管理员登录</p>
      </div>
    </div>
    <form id="login-form" novalidate>
      <div class="field">
        <label for="pw-input">管理员密码</label>
        <input type="password" id="pw-input" class="input" placeholder="请输入密码"
               autocomplete="current-password" aria-describedby="login-err" />
        <p id="login-err" class="field-err" role="alert"></p>
      </div>
      <button type="submit" class="btn btn-primary btn-lg btn-block" id="login-btn">登录</button>
    </form>
  </div>
</div>

<!-- 应用 -->
<main class="app">
  <aside id="sidebar" class="sidebar">
    <div class="sidebar-brand">
      <span class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 4c4.1 0 7.5 2.7 7.5 6c0 1.9 -1 3.6 -2.7 4.7l.7 3.3l-3.3 -1.7c-.7 .2 -1.4 .3 -2.2 .3c-4.1 0 -7.5 -2.7 -7.5 -6s3.4 -6 7.5 -6z"/>
          <circle cx="9.8" cy="10" r=".9" fill="#ffffff" stroke="none"/>
          <circle cx="14.2" cy="10" r=".9" fill="#ffffff" stroke="none"/>
        </svg>
      </span>
      <div class="brand-text">
        <span class="brand-name" id="brand-title">微信服务管理后台</span>
        <span class="brand-domain mono" id="brand-domain">—</span>
      </div>
    </div>
    <nav class="sidebar-nav" aria-label="管理导航">
      <span class="nav-group" aria-hidden="true">公众号</span>
      <a class="nav-row active" href="#overview" id="nav-overview" aria-current="page">
        <span class="nav-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M5 4a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z"/>
            <path d="M5 13a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z"/>
            <path d="M14 4a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z"/>
            <path d="M14 15a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v2a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z"/>
          </svg>
        </span>
        <span>工作台</span>
      </a>
      <a class="nav-row" href="#config" id="nav-config">
        <span class="nav-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M10.325 4.317c.426 -1.756 2.924 -1.756 3.35 0a1.724 1.724 0 0 0 2.573 1.066c1.543 -.94 3.31 .826 2.37 2.37a1.724 1.724 0 0 0 1.065 2.572c1.756 .426 1.756 2.924 0 3.35a1.724 1.724 0 0 0 -1.066 2.573c.94 1.543 -.826 3.31 -2.37 2.37a1.724 1.724 0 0 0 -2.572 1.065c-.426 1.756 -2.924 1.756 -3.35 0a1.724 1.724 0 0 0 -2.573 -1.066c-1.543 .94 -3.31 -.826 -2.37 -2.37a1.724 1.724 0 0 0 -1.065 -2.572c-1.756 -.426 -1.756 -2.924 0 -3.35a1.724 1.724 0 0 0 1.066 -2.573c-.94 -1.543 .826 -3.31 2.37 -2.37c1 .608 2.296 .07 2.572 -1.065z"/>
            <path d="M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0z"/>
          </svg>
        </span>
        <span>公众号接入</span>
      </a>
      <span class="nav-group" aria-hidden="true">用户与核销</span>
      <a class="nav-row" href="#users" id="nav-users">
        <span class="nav-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M9 7m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0"/>
            <path d="M3 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2"/>
            <path d="M16 3.13a4 4 0 0 1 0 7.75"/>
          </svg>
        </span>
        <span>关注用户</span>
      </a>
      <a class="nav-row" href="#codes" id="nav-codes">
        <span class="nav-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 10a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/>
            <path d="M21 12a9 9 0 1 1 -18 0a9 9 0 0 1 18 0z"/>
            <path d="M12.5 11.5l-4 4l1.5 1.5"/>
          </svg>
        </span>
        <span>验证码日志</span>
      </a>
      <span class="nav-group" aria-hidden="true">服务运维</span>
      <a class="nav-row" href="#security" id="nav-security">
        <span class="nav-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 3a12 12 0 0 0 8.5 3a12 12 0 0 1 -8.5 15a12 12 0 0 1 -8.5 -15a12 12 0 0 0 8.5 -3z"/>
            <path d="M9 12l2 2l4 -4"/>
          </svg>
        </span>
        <span>安全设置</span>
      </a>
      <a class="nav-row" href="#health" id="nav-health">
        <span class="nav-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M3 12h4l3 8l4 -16l3 8h4"/>
          </svg>
        </span>
        <span>运行监控</span>
      </a>
    </nav>
    <div class="sidebar-footer mono" id="sidebar-footer">__VERSION__</div>
  </aside>

  <div class="main">
    <header class="topbar">
      <button type="button" id="drawer-toggle" class="icon-btn" aria-label="打开导航菜单" aria-expanded="false" aria-controls="sidebar">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M4 6l16 0"/>
          <path d="M4 12l16 0"/>
          <path d="M4 18l16 0"/>
        </svg>
      </button>
      <span class="topbar-label">微信公众号服务</span>
      <button type="button" id="logout-btn" class="btn btn-outline">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M14 8v-2a2 2 0 0 0 -2 -2h-7a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h7a2 2 0 0 0 2 -2v-2"/>
          <path d="M9 12h12"/>
          <path d="M16 16l4 -4l-4 -4"/>
        </svg>
        退出登录
      </button>
    </header>

    <div class="content">

      <!-- 概览 -->
      <div class="page active" id="page-overview">
        <header class="page-head">
          <div><h1>工作台</h1><p>查看关注与验证码用量，完成接入配置或排查运行问题。</p></div>
        </header>
        <div class="panels">
          <section class="overview-banner" aria-labelledby="overview-integration">
            <div><h2 id="overview-integration">公众号接入</h2><p id="overview-config-state" role="status">正在读取回调配置…</p></div>
            <a class="btn btn-outline" href="#config">打开接入配置 <span aria-hidden="true">↗</span></a>
          </section>
          <div class="overview-subhead">
            <h2 id="overview-stats-heading">业务概览</h2>
            <button type="button" class="btn btn-outline" id="refresh-overview-btn">刷新数据</button>
          </div>
          <p class="section-status" id="overview-stats-status" role="status">正在加载业务数据…</p>
          <div class="stat-grid stat-grid-4" id="overview-stats" role="group" aria-labelledby="overview-stats-heading" aria-busy="true">
            <div class="stat-card">
              <div class="stat-label">当前关注人数</div>
              <div class="stat-value" id="stat-total">—</div>
              <div class="stat-sub">活跃订阅</div>
            </div>
            <div class="stat-card">
              <div class="stat-label">今日新增关注</div>
              <div class="stat-value" id="stat-today-new">—</div>
              <div class="stat-sub">当日数据</div>
            </div>
            <div class="stat-card">
              <div class="stat-label">今日验证码</div>
              <div class="stat-value" id="stat-today-codes">—</div>
              <div class="stat-sub">当日生成</div>
            </div>
            <div class="stat-card">
              <div class="stat-label">验证码总计</div>
              <div class="stat-value" id="stat-total-codes">—</div>
              <div class="stat-sub"><span id="stat-used-codes">—</span> 已使用 · <span id="stat-expired-codes">—</span> 已过期</div>
            </div>
          </div>
          <div class="overview-layout">
            <section class="panel" aria-labelledby="overview-workflows">
              <div class="panel-head"><h2 id="overview-workflows">常用操作</h2></div>
              <ul class="workflow-list" role="list">
                <li><a class="workflow-link" href="#users"><div><strong>查询关注用户</strong><small>按 OpenID 搜索，查看该用户的验证码记录</small></div><span aria-hidden="true">↗</span></a></li>
                <li><a class="workflow-link" id="overview-codes-link" href="#codes"><div><strong>核对验证码记录</strong><small>区分有效、已使用和已过期的验证码</small></div><span aria-hidden="true">↗</span></a></li>
                <li><a class="workflow-link" href="#health"><div><strong>排查运行问题</strong><small>查看 HTTP 指标、存储状态与最近事件</small></div><span aria-hidden="true">↗</span></a></li>
              </ul>
            </section>
            <section class="panel" aria-labelledby="overview-flow">
              <div class="panel-head"><h2 id="overview-flow">验证码如何流转</h2></div>
              <ol class="step-list" role="list">
                <li class="step"><span class="step-num" aria-hidden="true">1</span><div class="step-body"><strong>接收公众号消息</strong><p>微信将关注、消息和菜单事件发往 <code class="code-chip">/wx</code>。</p></div></li>
                <li class="step"><span class="step-num" aria-hidden="true">2</span><div class="step-body"><strong>发放验证码</strong><p>发送「验证码」或点击相应菜单，获取 6 位验证码。</p></div></li>
                <li class="step"><span class="step-num" aria-hidden="true">3</span><div class="step-body"><strong>上游单次核销</strong><p>持服务令牌查询验证码，成功后不能再次使用。</p></div></li>
              </ol>
            </section>
          </div>
        </div>
      </div>

      <!-- 微信配置 -->
      <div class="page" id="page-config">
        <header class="page-head">
          <div><h1>公众号接入</h1><p>配置微信回调、接入凭证、关注回复与验证码菜单。</p></div>
        </header>
        <div class="panels">
          <section class="panel" aria-labelledby="callback-heading">
            <div class="panel-head"><h2 id="callback-heading">微信服务器回调</h2></div>
            <p class="panel-note">复制当前访问域名的回调地址，填入微信公众平台的服务器配置。保存 Token 后，可测试本服务的明文签名；通过不代表微信已完成接入或加密验证。</p>
            <div class="endpoint">
              <code class="code-chip" id="guide-url"></code>
              <button type="button" class="btn btn-outline" id="copy-callback-btn">复制地址</button>
              <button type="button" class="btn btn-outline" id="verify-btn">测试明文签名</button>
            </div>
            <p class="section-status" id="callback-copy-status" role="status"></p>
            <div class="result-panel" id="verify-result" hidden><pre id="verify-pre" class="result-pre" role="status"></pre></div>
          </section>
          <div class="panel panel-compact filter-bar" id="config-load-status">
            <span class="section-status" id="config-load-message" role="status">正在读取已保存配置…</span>
            <button type="button" class="btn btn-outline" id="retry-config-btn" hidden>重试读取</button>
          </div>
          <section class="panel" data-config-fields inert>
            <div class="panel-head"><h2>站点设置</h2></div>
            <div class="form-grid">
              <div class="field">
                <label for="cfg-site-name">站点名称</label>
                <input type="text" id="cfg-site-name" class="input" placeholder="微信服务管理后台" />
                <p class="field-hint">显示在侧栏和浏览器标签页</p>
              </div>
              <div class="field">
                <label for="cfg-domain">自定义域名</label>
                <input type="text" id="cfg-domain" class="input mono" placeholder="auth.example.com" />
                <p class="field-hint">用于展示，不影响实际路由</p>
              </div>
            </div>
          </section>
          <section class="panel" data-config-fields inert>
            <div class="panel-head"><h2>接入参数</h2></div>
            <div class="form-grid">
              <div class="field">
                <label for="cfg-token">Token（令牌）</label>
                <input type="text" id="cfg-token" class="input" placeholder="与公众平台后台保持一致" />
                <p class="field-hint">用于验证消息来自微信服务器</p>
              </div>
              <div class="field">
                <label for="cfg-appid">AppID</label>
                <input type="text" id="cfg-appid" class="input mono" placeholder="wx..." />
                <p class="field-hint">公众号的唯一凭证</p>
              </div>
              <div class="field">
                <label for="cfg-appsecret">AppSecret</label>
                <input type="password" id="cfg-appsecret" class="input" placeholder="留空表示不修改" autocomplete="new-password" />
                <p class="field-hint">当前值已脱敏显示，重新填写即可覆盖</p>
              </div>
              <div class="field">
                <label for="cfg-appsecret-masked">AppSecret 当前值（脱敏）</label>
                <input type="text" id="cfg-appsecret-masked" class="input mono" readonly tabindex="-1" />
              </div>
              <div class="field">
                <label for="cfg-aeskey">EncodingAESKey（消息加解密密钥）</label>
                <input type="password" id="cfg-aeskey" class="input" placeholder="43 位字符串，留空表示不修改" autocomplete="new-password" />
                <p class="field-hint">当前值已脱敏显示，重新填写即可覆盖</p>
              </div>
              <div class="field">
                <label for="cfg-aeskey-masked">EncodingAESKey 当前值（脱敏）</label>
                <input type="text" id="cfg-aeskey-masked" class="input mono" readonly tabindex="-1" />
              </div>
            </div>
          </section>
          <section class="panel" data-config-fields inert>
            <div class="panel-head"><h2>消息设置</h2></div>
            <div class="field">
              <label for="cfg-welcome">关注欢迎语</label>
              <textarea id="cfg-welcome" class="input" rows="3" placeholder="感谢关注！"></textarea>
            </div>
          </section>
          <div class="panel save-bar">
            <button type="button" class="btn btn-primary" id="save-config-btn" disabled>保存配置</button>
            <span class="status-msg" id="config-status" role="status" aria-live="polite" hidden>
              <span class="dot" aria-hidden="true"></span><span class="msg"></span>
            </span>
          </div>
          <section class="panel">
            <div class="panel-head"><h2>自定义菜单</h2></div>
            <p class="panel-note">点击按钮将在公众号底部创建「获取验证码」菜单。用户点击后自动生成 6 位验证码并回复。</p>
            <p class="panel-note muted">需先保存正确的 AppID 和 AppSecret，菜单创建后约 1 分钟生效（或取消关注后重新关注立即生效）。</p>
            <div class="panel-actions">
              <button type="button" class="btn btn-primary" id="create-menu-btn" disabled>创建菜单</button>
            </div>
            <div class="menu-result" id="menu-result" role="status" aria-live="polite"></div>
          </section>
        </div>
      </div>

      <!-- 用户管理 -->
      <div class="page" id="page-users">
        <header class="page-head">
          <div><h1>关注用户</h1><p>查询关注记录，或按 OpenID 查看该用户的验证码日志。</p></div>
        </header>
        <div class="panels">
          <section class="panel panel-compact">
            <form id="user-search-form" class="search-bar">
              <input type="text" id="user-search-input" class="input mono search-input" placeholder="输入 OpenID 搜索用户…" aria-label="搜索 OpenID" />
              <button type="submit" class="btn btn-primary" id="search-btn">搜索</button>
              <button type="button" class="btn btn-outline" id="clear-search-btn">清除</button>
            </form>
          </section>
          <section class="panel panel-table">
            <div class="table-wrap">
              <table>
                <thead>
                  <tr>
                    <th scope="col">OpenID</th>
                    <th scope="col">昵称</th>
                    <th scope="col">状态</th>
                    <th scope="col">首次关注</th>
                    <th scope="col">最近变更</th>
                    <th scope="col" class="ta-right">操作</th>
                  </tr>
                </thead>
                <tbody id="user-tbody" aria-busy="true"></tbody>
              </table>
            </div>
            <div class="pagination">
              <button type="button" class="btn btn-outline" id="prev-btn" disabled>上一页</button>
              <span class="page-info" id="page-info">第 1 页</span>
              <button type="button" class="btn btn-outline" id="next-btn" disabled>下一页</button>
            </div>
          </section>
        </div>
      </div>

      <!-- 验证日志 -->
      <div class="page" id="page-codes">
        <header class="page-head">
          <div><h1>验证码日志</h1><p>查看发放记录、核销状态与有效期限。</p></div>
        </header>
        <div class="panels">
          <section class="panel panel-compact filter-bar" id="codes-filter-bar" hidden>
            <span class="filter-label">筛选用户 · <span class="mono" id="codes-filter-id"></span></span>
            <button type="button" class="btn btn-outline" id="clear-filter-btn">清除筛选</button>
          </section>
          <section class="panel panel-table">
            <div class="table-wrap">
              <table>
                <thead>
                  <tr>
                    <th scope="col">ID</th>
                    <th scope="col">OpenID</th>
                    <th scope="col">验证码</th>
                    <th scope="col">状态</th>
                    <th scope="col">创建时间</th>
                    <th scope="col">过期时间</th>
                  </tr>
                </thead>
                <tbody id="codes-tbody" aria-busy="true"></tbody>
              </table>
            </div>
            <div class="pagination">
              <button type="button" class="btn btn-outline" id="codes-prev-btn" disabled>上一页</button>
              <span class="page-info" id="codes-page-info">第 1 页</span>
              <button type="button" class="btn btn-outline" id="codes-next-btn" disabled>下一页</button>
              <span class="page-info total-info" id="codes-total-info">共 0 条</span>
            </div>
          </section>
        </div>
      </div>

      <!-- 安全设置 -->
      <div class="page" id="page-security">
        <header class="page-head">
          <h1>安全设置</h1>
          <p>修改管理员登录密码与接口验证</p>
        </header>
        <div class="panels">
          <section class="panel">
            <div class="panel-head"><h2>修改密码</h2></div>
            <form id="change-pw-form" novalidate>
              <div class="form-grid">
                <div class="field">
                  <label for="new-pw">新密码</label>
                  <input type="password" id="new-pw" class="input" placeholder="至少 8 位" autocomplete="new-password" aria-describedby="new-pw-err" />
                  <p id="new-pw-err" class="field-err" role="alert"></p>
                </div>
                <div class="field">
                  <label for="new-pw2">确认新密码</label>
                  <input type="password" id="new-pw2" class="input" placeholder="再次输入" autocomplete="new-password" aria-describedby="new-pw2-err" />
                  <p id="new-pw2-err" class="field-err" role="alert"></p>
                </div>
              </div>
              <div class="panel-actions">
                <button type="submit" class="btn btn-primary" id="change-pw-btn">更新密码</button>
                <button type="button" class="btn btn-outline" id="logout-btn-2">退出登录</button>
              </div>
            </form>
          </section>
          <section class="panel">
            <div class="panel-head"><h2>上游接口</h2></div>
            <p class="panel-note">由服务端配置访问令牌。令牌不在此页面展示，也不要放入浏览器端代码。</p>
            <div class="kv"><span class="k">单次核销</span><code class="v">GET /api/wechat/user</code></div>
            <div class="kv"><span class="k">用户列表</span><code class="v">GET /users</code></div>
          </section>
        </div>
      </div>

      <!-- 系统状态 -->
      <div class="page" id="page-health">
        <header class="page-head">
          <div><h1>运行监控</h1><p>查看服务存储、HTTP 请求指标与最近的监控事件。</p></div>
          <button type="button" class="btn btn-outline" id="refresh-health-btn">刷新状态</button>
        </header>
        <div class="panels">
          <div class="stat-grid stat-grid-3">
            <div class="stat-card">
              <div class="stat-label">运行时间</div>
              <div class="stat-value stat-value--sm mono" id="health-uptime">—</div>
            </div>
            <div class="stat-card">
              <div class="stat-label">内存使用</div>
              <div class="stat-value stat-value--sm" id="health-memory">—</div>
              <div class="stat-sub" id="health-memory-detail">—</div>
            </div>
            <div class="stat-card">
              <div class="stat-label">数据库状态</div>
              <div class="stat-value stat-value--sm" id="health-db">—</div>
              <div class="stat-sub" id="health-db-detail">—</div>
            </div>
          </div>
          <section class="panel">
            <div class="panel-head"><h2>服务信息</h2></div>
            <div class="kv"><span class="k">服务版本</span><span class="v">__VERSION__</span></div>
            <div class="kv"><span class="k">域名</span><span class="v" id="health-domain">—</span></div>
            <div class="kv"><span class="k">数据库连接池</span><span class="v" id="health-db-conns">—</span></div>
          </section>
          <section class="panel" aria-labelledby="monitor-metrics-heading">
            <div class="panel-head"><h2 id="monitor-metrics-heading">HTTP 请求指标</h2></div>
            <p class="section-status" id="monitor-status" role="status">正在读取监控快照…</p>
            <div class="kv"><span class="k">请求量 / 错误率</span><span class="v" id="monitor-traffic">—</span></div>
            <div class="kv"><span class="k">每秒请求 / 活跃请求</span><span class="v" id="monitor-rate">—</span></div>
            <div class="kv"><span class="k">P95 / P99 耗时</span><span class="v" id="monitor-latency">—</span></div>
            <div class="kv"><span class="k">CPU 使用率</span><span class="v" id="monitor-cpu">—</span></div>
          </section>
          <section class="panel" aria-labelledby="monitor-events-heading">
            <div class="panel-head"><h2 id="monitor-events-heading">最近事件</h2></div>
            <div class="monitor-toolbar">
              <label for="monitor-level">事件级别</label>
              <select class="input" id="monitor-level">
                <option value="all">全部级别</option>
                <option value="info">信息</option>
                <option value="warn">警告</option>
                <option value="error">错误</option>
                <option value="critical">严重</option>
              </select>
            </div>
            <p class="section-status" id="monitor-events-status" role="status"></p>
            <ol class="monitor-events" id="monitor-events" aria-labelledby="monitor-events-heading" role="list" hidden></ol>
          </section>
          <section class="panel" aria-labelledby="monitor-alert-heading">
            <div class="panel-head"><h2 id="monitor-alert-heading">通知联调</h2></div>
            <p class="panel-note">触发一条测试事件，并按部署中的级别和通知通道配置处理。提交成功不代表邮件、短信或 Webhook 已送达。</p>
            <div class="panel-actions"><button type="button" class="btn btn-outline" id="test-alert-btn">触发测试告警</button><span class="section-status" id="test-alert-status" role="status"></span></div>
          </section>
        </div>
      </div>

    </div>
  </div>
</main>

<div id="drawer-backdrop" class="drawer-backdrop" aria-hidden="true"></div>
<div id="toast" class="toast" role="status" aria-live="polite"></div>

<script>
(function () {
'use strict';

var BASE = '';
var PAGES = ['overview', 'config', 'users', 'codes', 'security', 'health'];
var pageSize = 20;
var codePageSize = 20;
var SVG_NS = 'http://www.w3.org/2000/svg';
var ICON_COPY = ['M7 9.667a2.667 2.667 0 0 1 2.667 -2.667h8.666a2.667 2.667 0 0 1 2.667 2.667v8.666a2.667 2.667 0 0 1 -2.667 2.667h-8.666a2.667 2.667 0 0 1 -2.667 -2.667l0 -8.666', 'M4.012 16.737a2.005 2.005 0 0 1 -1.012 -1.737v-10c0 -1.1 .9 -2 2 -2h10c.75 0 1.158 .385 1.5 1'];
var ICON_CLOSE = ['M18 6l-12 12', 'M6 6l12 12'];

var token = sessionStorage.getItem('admin_token') || '';
var currentRoute = null;
var curPage = 1;
var codePage = 1;
var codesFiltered = null;
var codesRequest = 0;
var configLoaded = false;
var configLoading = false;
var monitorEvents = null;
var monitorRequest = 0;

function $(id) { return document.getElementById(id); }

// ── 通用工具 ──────────────────────────────────────────────────────
function svgIcon(paths, size) {
  var s = document.createElementNS(SVG_NS, 'svg');
  s.setAttribute('viewBox', '0 0 24 24');
  s.setAttribute('fill', 'none');
  s.setAttribute('stroke', 'currentColor');
  s.setAttribute('stroke-width', '1.5');
  s.setAttribute('stroke-linecap', 'round');
  s.setAttribute('stroke-linejoin', 'round');
  s.setAttribute('aria-hidden', 'true');
  s.setAttribute('width', String(size));
  s.setAttribute('height', String(size));
  for (var i = 0; i < paths.length; i++) {
    var p = document.createElementNS(SVG_NS, 'path');
    p.setAttribute('d', paths[i]);
    s.appendChild(p);
  }
  return s;
}

function statusChip(kind, label) {
  var chip = document.createElement('span');
  chip.className = 'chip chip-' + kind;
  var dot = document.createElement('span');
  dot.className = 'dot';
  dot.setAttribute('aria-hidden', 'true');
  chip.appendChild(dot);
  chip.appendChild(document.createTextNode(label));
  return chip;
}

function textCell(value, className) {
  var td = document.createElement('td');
  if (className) td.className = className;
  td.textContent = value == null ? '' : String(value);
  return td;
}

function tsCell(value) {
  return textCell(fmtDate(value), 'ts-cell');
}

function setErr(inputId, errId, message) {
  var input = $(inputId);
  var box = $(errId);
  box.textContent = message || '';
  if (message) input.setAttribute('aria-invalid', 'true');
  else input.removeAttribute('aria-invalid');
}

function busy(btn, label) {
  var old = btn.textContent;
  btn.disabled = true;
  btn.setAttribute('aria-busy', 'true');
  if (label) btn.textContent = label;
  return function () {
    btn.disabled = false;
    btn.removeAttribute('aria-busy');
    btn.textContent = old;
  };
}

function showStatus(el, message, isErr) {
  el.hidden = false;
  el.querySelector('.msg').textContent = message;
  if (isErr) el.classList.add('err');
  else el.classList.remove('err');
}

async function copyText(text) {
  try {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch (e) { /* 回退到 execCommand */ }
  try {
    var ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.cssText = 'position:absolute;left:-9999px;top:0';
    document.body.appendChild(ta);
    ta.select();
    var ok = document.execCommand('copy');
    ta.remove();
    return ok;
  } catch (e) {
    return false;
  }
}

function toast(message, type) {
  var el = document.createElement('div');
  el.className = 'toast-item' + (type === 'ok' ? ' ok' : ' err');
  var dot = document.createElement('span');
  dot.className = 'dot';
  dot.setAttribute('aria-hidden', 'true');
  var text = document.createElement('span');
  text.textContent = message;
  el.appendChild(dot);
  el.appendChild(text);
  if (type !== 'ok') {
    var btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'toast-x';
    btn.setAttribute('aria-label', '关闭提示');
    btn.appendChild(svgIcon(ICON_CLOSE, 14));
    btn.addEventListener('click', function () { el.remove(); });
    el.appendChild(btn);
  }
  $('toast').appendChild(el);
  if (type === 'ok') setTimeout(function () { el.remove(); }, 3000);
}

function authH() { return { 'Authorization': 'Bearer ' + token }; }

async function apiFetch(path) {
  var r = await fetch(BASE + path, { headers: authH() });
  if (r.status === 401) { logout(); return null; }
  if (!r.ok) return null;
  return r.json();
}

async function dashboardFetch(path) {
  try {
    return await apiFetch(path);
  } catch (err) {
    return null;
  }
}

function fmtDate(s) {
  if (!s) return '—';
  return new Date(s).toLocaleString('zh-CN', { year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit' });
}

// ── 抽屉（移动端导航） ────────────────────────────────────────────
function openDrawer() {
  document.body.classList.add('drawer-open');
  document.querySelector('.main').inert = true;
  $('drawer-toggle').setAttribute('aria-expanded', 'true');
  $('nav-overview').focus();
}

function closeDrawer() {
  if (!document.body.classList.contains('drawer-open')) return;
  document.body.classList.remove('drawer-open');
  document.querySelector('.main').inert = false;
  $('drawer-toggle').setAttribute('aria-expanded', 'false');
  if (document.activeElement && document.activeElement.closest('#sidebar')) {
    $('drawer-toggle').focus();
  }
}

function toggleDrawer() {
  if (document.body.classList.contains('drawer-open')) closeDrawer();
  else openDrawer();
}

// ── 路由：URL 即状态 ──────────────────────────────────────────────
function rout() {
  var name = location.hash.slice(1);
  if (PAGES.indexOf(name) < 0) name = 'overview';
  if (name === currentRoute) return;
  currentRoute = name;

  var pages = document.querySelectorAll('.page');
  for (var i = 0; i < pages.length; i++) {
    pages[i].classList.toggle('active', pages[i].id === 'page-' + name);
  }
  var rows = document.querySelectorAll('.nav-row');
  for (var j = 0; j < rows.length; j++) {
    var on = rows[j].id === 'nav-' + name;
    rows[j].classList.toggle('active', on);
    if (on) rows[j].setAttribute('aria-current', 'page');
    else rows[j].removeAttribute('aria-current');
  }
  closeDrawer();

  if (name === 'users') { curPage = 1; loadUsers(); }
  else if (name === 'codes') { if (codesFiltered) renderCodesForUser(); else { codePage = 1; loadCodes(); } }
  else if (name === 'health') refreshHealth();
  else if (name === 'overview') loadDetailedStats();
  else if (name === 'config') { if (!configLoaded) loadConfig(); }
}

function ensureRoute() {
  var name = location.hash.slice(1);
  if (PAGES.indexOf(name) < 0) location.hash = 'overview';
  else rout();
}

// ── 登录 / 登出 ───────────────────────────────────────────────────
function setLoggedOut() {
  document.body.classList.remove('is-logged-in');
  $('pw-input').focus();
}

async function testToken() {
  var r = await fetch(BASE + '/admin/stats', { headers: authH() });
  return r.ok;
}

function showApp() {
  document.body.classList.add('is-logged-in');
  $('guide-url').textContent = new URL('/wx', location.origin).href;
  loadConfig();
  ensureRoute();
}

async function doLogin(e) {
  e.preventDefault();
  var pw = $('pw-input').value;
  if (!pw) { setErr('pw-input', 'login-err', '请输入密码'); $('pw-input').focus(); return; }
  setErr('pw-input', 'login-err', '');
  var done = busy($('login-btn'), '登录中…');
  try {
    var r = await fetch(BASE + '/admin/login', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ password: pw }),
    });
    if (r.ok) {
      var d = await r.json();
      token = d.token;
      sessionStorage.setItem('admin_token', token);
      done();
      showApp();
    } else {
      done();
      setErr('pw-input', 'login-err', r.status === 401 ? '密码错误，请重试' : '登录失败，请稍后重试');
    }
  } catch (err) {
    done();
    setErr('pw-input', 'login-err', '网络错误，请稍后重试');
  }
}

function logout() {
  token = '';
  sessionStorage.removeItem('admin_token');
  location.reload();
}

// ── 概览 ──────────────────────────────────────────────────────────
async function loadDetailedStats() {
  var btn = $('refresh-overview-btn');
  if (btn.disabled) return;
  var done = busy(btn, '刷新中…');
  var status = $('overview-stats-status');
  var grid = $('overview-stats');
  grid.setAttribute('aria-busy', 'true');
  status.textContent = '正在加载业务数据…';
  try {
    var r = await dashboardFetch('/admin/stats/detailed');
    if (!r) {
      status.textContent = '业务数据读取失败，请刷新重试。';
      return;
    }
    $('stat-total').textContent = r.total_subscribers.toLocaleString();
    $('stat-today-new').textContent = r.today_new_users.toLocaleString();
    $('stat-today-codes').textContent = r.today_codes.toLocaleString();
    $('stat-total-codes').textContent = r.total_codes.toLocaleString();
    $('stat-used-codes').textContent = r.used_codes.toLocaleString();
    $('stat-expired-codes').textContent = r.expired_codes.toLocaleString();
    status.textContent = '更新于 ' + new Date().toLocaleTimeString('zh-CN');
  } finally {
    grid.removeAttribute('aria-busy');
    done();
  }
}

// ── 配置 ──────────────────────────────────────────────────────────
async function loadConfig() {
  if (configLoading) return;
  configLoading = true;
  var retry = $('retry-config-btn');
  var loadStatus = $('config-load-status');
  loadStatus.hidden = false;
  retry.hidden = true;
  $('config-load-message').textContent = '正在读取已保存配置…';
  $('save-config-btn').disabled = true;
  $('create-menu-btn').disabled = true;
  var fields = document.querySelectorAll('[data-config-fields]');
  fields.forEach(function (section) { section.inert = true; });
  var r = await dashboardFetch('/admin/config');
  configLoading = false;
  if (!r) {
    configLoaded = false;
    $('overview-config-state').textContent = '无法读取已保存的回调配置。';
    $('config-load-message').textContent = '配置读取失败。请重试后再修改。';
    retry.hidden = false;
    return;
  }
  configLoaded = true;
  $('cfg-token').value = r.wechat_token;
  $('cfg-appid').value = r.wechat_appid;
  $('cfg-appsecret-masked').value = r.wechat_appsecret_masked;
  $('cfg-aeskey-masked').value = r.wechat_encoding_aes_key;
  $('cfg-welcome').value = r.welcome_message;
  $('cfg-domain').value = r.domain;

  var name = r.site_name || '微信服务管理后台';
  $('cfg-site-name').value = r.site_name;
  $('page-title').textContent = name;
  $('brand-title').textContent = name;
  $('login-title').textContent = name;
  $('brand-domain').textContent = r.domain || '—';
  $('login-subtitle').textContent = '管理员登录 · ' + (r.domain || '');
  $('health-domain').textContent = r.domain || '—';
  $('overview-config-state').textContent = r.wechat_token
    ? '已保存回调 Token，可测试签名或调整接入设置。'
    : '尚未设置回调 Token。配置并保存后即可测试签名。';
  loadStatus.hidden = true;
  fields.forEach(function (section) { section.inert = false; });
  $('save-config-btn').disabled = false;
  $('create-menu-btn').disabled = false;
}

async function saveConfig() {
  var btn = $('save-config-btn');
  var status = $('config-status');
  var body = {
    wechat_token: $('cfg-token').value,
    wechat_appid: $('cfg-appid').value,
    wechat_appsecret: $('cfg-appsecret').value || undefined,
    wechat_encoding_aes_key: $('cfg-aeskey').value || undefined,
    welcome_message: $('cfg-welcome').value,
    site_name: $('cfg-site-name').value,
    domain: $('cfg-domain').value,
  };
  var done = busy(btn, '保存中…');
  try {
    var r = await fetch(BASE + '/admin/config', {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json', ...authH() },
      body: JSON.stringify(body),
    });
    done();
    if (r.ok) {
      $('cfg-appsecret').value = '';
      $('cfg-aeskey').value = '';
      showStatus(status, '配置已保存');
      toast('配置已保存', 'ok');
      await loadConfig();
    } else {
      showStatus(status, '保存失败，请检查连接', true);
    }
  } catch (err) {
    done();
    showStatus(status, '网络错误，保存失败', true);
  }
}

async function createMenu() {
  var btn = $('create-menu-btn');
  var result = $('menu-result');
  var done = busy(btn, '创建中…');
  try {
    var r = await fetch(BASE + '/admin/menu/create', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', ...authH() },
    });
    var d = await r.json();
    if (d.success) {
      result.classList.remove('err');
      result.classList.add('ok');
      result.textContent = d.message;
      result.prepend(document.createTextNode('✓ '));
      toast('菜单创建成功', 'ok');
    } else {
      result.classList.remove('ok');
      result.classList.add('err');
      result.textContent = d.message;
      result.prepend(document.createTextNode('✗ '));
      toast('菜单创建失败', 'err');
    }
  } catch (e) {
    result.classList.remove('ok');
    result.classList.add('err');
    result.textContent = '请求失败：' + e.message;
    toast('请求失败', 'err');
  }
  done();
}

// ── 用户管理 ──────────────────────────────────────────────────────
function skeletonRows(tbody, cols, rows) {
  var frag = document.createDocumentFragment();
  for (var i = 0; i < rows; i++) {
    var tr = document.createElement('tr');
    for (var c = 0; c < cols; c++) {
      var td = document.createElement('td');
      var bar = document.createElement('span');
      bar.className = 'skel';
      bar.style.width = (c === 0 ? 70 : (i % 2 ? 55 : 40)) + '%';
      td.appendChild(bar);
      tr.appendChild(td);
    }
    frag.appendChild(tr);
  }
  tbody.replaceChildren(frag);
}

function stateRow(colspan, message) {
  var tr = document.createElement('tr');
  tr.className = 'state-row';
  var td = document.createElement('td');
  td.colSpan = colspan;
  td.textContent = message;
  tr.appendChild(td);
  return tr;
}

function errorRow(colspan, message, retryFn) {
  var tr = document.createElement('tr');
  tr.className = 'state-row';
  var td = document.createElement('td');
  td.colSpan = colspan;
  var box = document.createElement('div');
  box.className = 'table-state';
  var msg = document.createElement('span');
  msg.textContent = message;
  var btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'btn btn-outline';
  btn.textContent = '重试';
  btn.addEventListener('click', retryFn);
  box.appendChild(msg);
  box.appendChild(btn);
  td.appendChild(box);
  tr.appendChild(td);
  return tr;
}

function copyIdCell(id) {
  var td = document.createElement('td');
  var btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'copy-id';
  btn.setAttribute('aria-label', '复制 OpenID：' + id);
  var txt = document.createElement('span');
  txt.className = 'id-txt';
  txt.textContent = id;
  btn.appendChild(txt);
  btn.appendChild(svgIcon(ICON_COPY, 14));
  var tip = document.createElement('span');
  tip.className = 'tip';
  tip.textContent = '已复制';
  tip.setAttribute('aria-hidden', 'true');
  btn.appendChild(tip);
  var timer = 0;
  btn.addEventListener('click', async function (e) {
    e.stopPropagation();
    var ok = await copyText(id);
    if (!ok) { toast('复制失败', 'err'); return; }
    btn.classList.add('copied');
    clearTimeout(timer);
    timer = setTimeout(function () { btn.classList.remove('copied'); }, 3000);
  });
  td.appendChild(btn);
  return td;
}

function renderUserRows(tbody, users) {
  var frag = document.createDocumentFragment();
  for (var i = 0; i < users.length; i++) {
    var u = users[i];
    var tr = document.createElement('tr');
    tr.appendChild(copyIdCell(u.openid));

    var nick = textCell(u.nickname || '—');
    if (!u.nickname) nick.classList.add('cell-muted');
    tr.appendChild(nick);

    var st = document.createElement('td');
    st.appendChild(statusChip(u.subscribe ? 'ok' : 'muted', u.subscribe ? '已关注' : '已取关'));
    tr.appendChild(st);

    tr.appendChild(tsCell(u.created_at));
    tr.appendChild(tsCell(u.updated_at));

    var act = document.createElement('td');
    act.className = 'ta-right';
    var link = document.createElement('button');
    link.type = 'button';
    link.className = 'text-btn';
    link.textContent = '查看验证码';
    link.addEventListener('click', function (openid) {
      return function () { viewUserCodes(openid); };
    }(u.openid));
    act.appendChild(link);
    tr.appendChild(act);

    frag.appendChild(tr);
  }
  tbody.replaceChildren(frag);
}

async function loadUsers() {
  var tbody = $('user-tbody');
  tbody.setAttribute('aria-busy', 'true');
  skeletonRows(tbody, 6, 5);
  $('prev-btn').disabled = true;
  $('next-btn').disabled = true;
  var r = await apiFetch('/admin/users?page=' + curPage + '&size=' + pageSize);
  tbody.removeAttribute('aria-busy');
  if (!r) {
    tbody.replaceChildren(errorRow(6, '用户列表加载失败', loadUsers));
    $('page-info').textContent = '第 ' + curPage + ' 页';
    return;
  }
  if (!r.length) {
    tbody.replaceChildren(stateRow(6, curPage === 1 ? '暂无关注用户' : '没有更多用户'));
    $('prev-btn').disabled = curPage <= 1;
    $('next-btn').disabled = true;
    $('page-info').textContent = '第 ' + curPage + ' 页';
    return;
  }
  renderUserRows(tbody, r);
  $('prev-btn').disabled = curPage <= 1;
  $('next-btn').disabled = r.length < pageSize;
  $('page-info').textContent = '第 ' + curPage + ' 页';
}

function prevPage() { if (curPage > 1) { curPage--; loadUsers(); } }
function nextPage() { curPage++; loadUsers(); }

async function searchUsers(e) {
  if (e) e.preventDefault();
  var q = $('user-search-input').value.trim();
  if (!q) { curPage = 1; loadUsers(); return; }
  var tbody = $('user-tbody');
  tbody.setAttribute('aria-busy', 'true');
  skeletonRows(tbody, 6, 3);
  $('prev-btn').disabled = true;
  $('next-btn').disabled = true;
  var r = await apiFetch('/admin/users/search?q=' + encodeURIComponent(q));
  tbody.removeAttribute('aria-busy');
  if (!r) {
    tbody.replaceChildren(errorRow(6, '搜索失败', function () { searchUsers(); }));
    $('page-info').textContent = '搜索出错';
    return;
  }
  if (!r.length) {
    tbody.replaceChildren(stateRow(6, '未找到匹配用户'));
    $('page-info').textContent = '搜索无结果';
    return;
  }
  renderUserRows(tbody, r);
  $('page-info').textContent = '搜索： ' + r.length + ' 条结果';
}

function clearSearch() {
  $('user-search-input').value = '';
  curPage = 1;
  loadUsers();
}

// ── 验证日志 ──────────────────────────────────────────────────────
function renderCodeRows(tbody, codes) {
  var now = new Date();
  var frag = document.createDocumentFragment();
  for (var i = 0; i < codes.length; i++) {
    var code = codes[i];
    var tr = document.createElement('tr');
    tr.appendChild(textCell(code.id, 'ts-cell'));
    tr.appendChild(copyIdCell(code.openid));
    tr.appendChild(textCell(code.code, 'code-cell'));

    var st = document.createElement('td');
    if (code.used) st.appendChild(statusChip('ok', '已使用'));
    else if (new Date(code.expires_at) < now) st.appendChild(statusChip('muted', '已过期'));
    else st.appendChild(statusChip('accent', '有效'));
    tr.appendChild(st);

    tr.appendChild(tsCell(code.created_at));
    tr.appendChild(tsCell(code.expires_at));
    frag.appendChild(tr);
  }
  tbody.replaceChildren(frag);
}

async function loadCodes() {
  var request = ++codesRequest;
  var tbody = $('codes-tbody');
  tbody.setAttribute('aria-busy', 'true');
  skeletonRows(tbody, 6, 5);
  $('codes-prev-btn').disabled = true;
  $('codes-next-btn').disabled = true;
  var r = await apiFetch('/admin/codes?page=' + codePage + '&size=' + codePageSize);
  if (request !== codesRequest) return;
  tbody.removeAttribute('aria-busy');
  if (!r) {
    tbody.replaceChildren(errorRow(6, '验证记录加载失败', loadCodes));
    $('codes-page-info').textContent = '加载失败';
    return;
  }
  var codes = r.codes || [];
  if (!codes.length) {
    tbody.replaceChildren(stateRow(6, codePage === 1 ? '暂无验证记录' : '没有更多记录'));
    $('codes-prev-btn').disabled = codePage <= 1;
    $('codes-next-btn').disabled = true;
    $('codes-page-info').textContent = '第 ' + codePage + ' 页';
    $('codes-total-info').textContent = '共 ' + r.total + ' 条';
    return;
  }
  renderCodeRows(tbody, codes);
  $('codes-prev-btn').disabled = codePage <= 1;
  $('codes-next-btn').disabled = codes.length < codePageSize;
  $('codes-page-info').textContent = '第 ' + codePage + ' 页';
  $('codes-total-info').textContent = '共 ' + r.total + ' 条';
}

function codesPrevPage() { if (codePage > 1) { codePage--; loadCodes(); } }
function codesNextPage() { codePage++; loadCodes(); }

async function viewUserCodes(openid) {
  codesFiltered = openid;
  $('codes-filter-id').textContent = openid;
  $('codes-filter-bar').hidden = false;
  if (currentRoute !== 'codes') { location.hash = 'codes'; return; }
  renderCodesForUser();
}

async function renderCodesForUser() {
  if (!codesFiltered) { clearCodesFilter(); return; }
  var request = ++codesRequest;
  var tbody = $('codes-tbody');
  tbody.setAttribute('aria-busy', 'true');
  skeletonRows(tbody, 6, 3);
  $('codes-prev-btn').disabled = true;
  $('codes-next-btn').disabled = true;
  var r = await apiFetch('/admin/users/' + encodeURIComponent(codesFiltered) + '/codes');
  if (request !== codesRequest) return;
  tbody.removeAttribute('aria-busy');
  if (!r) {
    tbody.replaceChildren(errorRow(6, '验证记录加载失败', renderCodesForUser));
    $('codes-page-info').textContent = '加载失败';
    return;
  }
  if (!r.length) tbody.replaceChildren(stateRow(6, '该用户暂无验证码记录'));
  else renderCodeRows(tbody, r);
  $('codes-page-info').textContent = '筛选结果';
  $('codes-total-info').textContent = '共 ' + r.length + ' 条';
}

function resetCodesFilter() {
  codesFiltered = null;
  $('codes-filter-bar').hidden = true;
  $('codes-filter-id').textContent = '';
}

function clearCodesFilter() {
  resetCodesFilter();
  codePage = 1;
  loadCodes();
}

// ── 安全设置 ──────────────────────────────────────────────────────
function validatePwFields() {
  var p1 = $('new-pw').value;
  var p2 = $('new-pw2').value;
  var e1 = '', e2 = '';
  if (!p1) e1 = '请输入新密码';
  else if (p1.length < 8) e1 = '密码至少 8 位';
  if (p1 && !p2) e2 = '请再次输入新密码';
  else if (p1 && p2 !== p1) e2 = '两次输入的密码不一致';
  setErr('new-pw', 'new-pw-err', e1);
  setErr('new-pw2', 'new-pw2-err', e2);
  if (e1) return 'new-pw';
  if (e2) return 'new-pw2';
  return null;
}

async function changePw(e) {
  e.preventDefault();
  var bad = validatePwFields();
  if (bad) { $(bad).focus(); return; }
  var p1 = $('new-pw').value;
  var done = busy($('change-pw-btn'), '更新中…');
  try {
    var r = await fetch(BASE + '/admin/config', {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json', ...authH() },
      body: JSON.stringify({ new_password: p1 }),
    });
    done();
    if (r.ok) {
      toast('密码已更新，请重新登录', 'ok');
      setTimeout(logout, 3000);
    } else {
      setErr('new-pw2', 'new-pw2-err', '更新失败，请检查连接后重试');
    }
  } catch (err) {
    done();
    setErr('new-pw2', 'new-pw2-err', '网络错误，更新失败');
  }
}

async function sha1hex(str) {
  var buf = await crypto.subtle.digest('SHA-1', new TextEncoder().encode(str));
  return Array.from(new Uint8Array(buf)).map(function (b) { return b.toString(16).padStart(2, '0'); }).join('');
}

async function testVerification() {
  var panel = $('verify-result');
  var pre = $('verify-pre');
  panel.hidden = false;
  pre.textContent = '正在获取 Token 并计算签名…';
  var done = busy($('verify-btn'), '请求中…');
  try {
    var cfg = await apiFetch('/admin/config');
    if (!cfg) {
      pre.textContent = '无法读取服务端配置，请重试。';
      done();
      return;
    }
    if (!cfg.wechat_token) {
      pre.textContent = '请先保存 Token，再进行验证。';
      done();
      return;
    }

    var timestamp = Math.floor(Date.now() / 1000).toString();
    var nonce = 'test_nonce_' + Math.random().toString(36).substring(7);
    var echostr = 'test_echostr_' + Date.now();
    var signature = await sha1hex([cfg.wechat_token, timestamp, nonce].sort().join(''));

    var url = BASE + '/wx?timestamp=' + timestamp + '&nonce=' + nonce + '&echostr=' + echostr + '&signature=' + signature;
    var r = await fetch(url);
    var status = r.status;
    var text = await r.text();

    pre.textContent = 'HTTP ' + status + '\n';

    if (status === 200 && text === echostr) {
      pre.textContent += '✓ 验证成功！签名匹配，echostr 已正确回传。';
      toast('验证成功', 'ok');
    } else if (status === 403) {
      pre.textContent += '✗ 验证失败：签名不匹配，请检查 Token 配置。';
      toast('验证失败', 'err');
    } else {
      pre.textContent += '✗ 未预期的响应';
      toast('验证失败', 'err');
    }
  } catch (e) {
    pre.textContent = '请求失败：' + e.message;
    toast('请求失败', 'err');
  }
  done();
}

// ── 系统状态 ──────────────────────────────────────────────────────
async function loadHealth() {
  var r = await dashboardFetch('/admin/health');
  if (!r) {
    if (token) toast('系统状态加载失败，请重试', 'err');
    return;
  }
  var s = r.uptime_seconds;
  var d = Math.floor(s / 86400);
  var h = Math.floor((s % 86400) / 3600);
  var m = Math.floor((s % 3600) / 60);
  $('health-uptime').textContent = d > 0 ? d + '天 ' + h + '时 ' + m + '分' : h + '时 ' + m + '分 ' + (s % 60) + '秒';
  $('health-memory').textContent = r.memory_used_mb + ' MB';
  $('health-memory-detail').textContent = '总计 ' + r.memory_total_mb + ' MB (' + (r.memory_total_mb ? Math.round(r.memory_used_mb / r.memory_total_mb * 100) : 0) + '%)';
  $('health-db').replaceChildren(statusChip(r.db_connected ? 'ok' : 'danger', r.db_connected ? '已连接' : '断开'));
  $('health-db-detail').textContent = r.db_connected ? '连接正常' : '未连接';
  $('health-db-conns').textContent = r.db_connections + ' 个连接';
}

async function refreshHealth() {
  var btn = $('refresh-health-btn');
  if (btn.disabled) return;
  var done = busy(btn, '刷新中…');
  try {
    await Promise.all([loadHealth(), loadMonitor()]);
  } finally {
    done();
  }
}

async function loadMonitor() {
  var request = ++monitorRequest;
  var status = $('monitor-status');
  status.textContent = '正在读取监控快照…';
  var r = await dashboardFetch('/admin/monitor');
  if (request !== monitorRequest) return;
  if (!r) {
    status.textContent = monitorEvents === null ? '监控快照读取失败，请刷新重试。' : '刷新失败，下方保留上一次读取的数据。';
    if (monitorEvents === null) $('monitor-events-status').textContent = '暂时无法读取事件。';
    return;
  }
  var m = r.requests;
  var samples = m.window_requests;
  var percent = new Intl.NumberFormat('zh-CN', { style: 'percent', maximumFractionDigits: 1 });
  $('monitor-traffic').textContent = samples.toLocaleString() + ' 次 / ' + (samples ? percent.format(m.window_errors / samples) : '—');
  $('monitor-rate').textContent = m.requests_per_second.toFixed(2) + ' 次/秒 / ' + m.active_requests.toLocaleString() + ' 个';
  $('monitor-latency').textContent = samples ? m.p95_response_time_ms.toFixed(1) + ' / ' + m.p99_response_time_ms.toFixed(1) + ' ms' : '无请求样本';
  $('monitor-cpu').textContent = percent.format(r.system.cpu_usage);
  status.textContent = '最近 ' + m.window_secs + ' 秒 · 错误含 HTTP 4xx 与 5xx · 更新于 ' + new Date(r.system.timestamp).toLocaleTimeString('zh-CN');
  monitorEvents = r.recent_events;
  renderMonitorEvents();
}

function renderMonitorEvents() {
  if (monitorEvents === null) return;
  var level = $('monitor-level').value;
  var labels = { info: ['ok', '信息'], warn: ['warn', '警告'], error: ['danger', '错误'], critical: ['danger', '严重'] };
  var items = document.createDocumentFragment();
  var count = 0;
  for (var event of monitorEvents) {
    if (level !== 'all' && level !== event.level) continue;
    var row = document.createElement('li');
    row.className = 'monitor-event';
    var time = document.createElement('time');
    time.dateTime = event.timestamp;
    time.textContent = fmtDate(event.timestamp);
    var meta = document.createElement('div');
    var type = labels[event.level];
    var category = document.createElement('small');
    category.textContent = ' · ' + event.category;
    meta.append(statusChip(type[0], type[1]), category);
    var text = document.createElement('p');
    text.textContent = event.message;
    row.append(time, meta, text);
    items.appendChild(row);
    count++;
  }
  var list = $('monitor-events');
  list.replaceChildren(items);
  list.hidden = count === 0;
  $('monitor-events-status').textContent = count ? '显示 ' + count + ' / ' + monitorEvents.length + ' 条最近事件' : (monitorEvents.length ? '没有符合筛选条件的事件。' : '本进程暂无监控事件。');
}

async function testAlert() {
  var done = busy($('test-alert-btn'), '触发中…');
  var status = $('test-alert-status');
  status.textContent = '';
  try {
    var r = await fetch(BASE + '/admin/monitor/test-alert', { method: 'POST', headers: authH() });
    if (r.status === 401) { logout(); return; }
    if (!r.ok || !(await r.json()).success) {
      status.textContent = '未能确认测试告警，重试前请检查事件列表。';
      return;
    }
    status.textContent = '已触发测试事件；请在已配置的通道中确认是否收到。';
    await loadMonitor();
  } catch (err) {
    status.textContent = '未能确认测试告警，重试前请检查事件列表。';
  } finally {
    done();
  }
}

// ── 事件绑定与启动 ────────────────────────────────────────────────
function bindEvents() {
  $('login-form').addEventListener('submit', doLogin);
  $('logout-btn').addEventListener('click', logout);
  $('logout-btn-2').addEventListener('click', logout);
  $('drawer-toggle').addEventListener('click', toggleDrawer);
  $('drawer-backdrop').addEventListener('click', closeDrawer);
  window.matchMedia('(max-width: 1023px)').addEventListener('change', function (e) {
    if (!e.matches) closeDrawer();
  });
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape') closeDrawer();
  });
  window.addEventListener('hashchange', rout);
  function openCodesLog() {
    if (currentRoute === 'codes') {
      if (codesFiltered) clearCodesFilter();
      closeDrawer();
    } else {
      resetCodesFilter();
    }
  }
  $('nav-codes').addEventListener('click', openCodesLog);
  $('overview-codes-link').addEventListener('click', openCodesLog);

  $('user-search-form').addEventListener('submit', searchUsers);
  $('clear-search-btn').addEventListener('click', clearSearch);
  $('prev-btn').addEventListener('click', prevPage);
  $('next-btn').addEventListener('click', nextPage);
  $('codes-prev-btn').addEventListener('click', codesPrevPage);
  $('codes-next-btn').addEventListener('click', codesNextPage);
  $('clear-filter-btn').addEventListener('click', clearCodesFilter);

  $('refresh-overview-btn').addEventListener('click', loadDetailedStats);
  $('retry-config-btn').addEventListener('click', loadConfig);
  $('copy-callback-btn').addEventListener('click', async function () {
    var copied = await copyText($('guide-url').textContent);
    $('callback-copy-status').textContent = copied ? '已复制回调地址。' : '复制失败，请手动选中地址复制。';
  });
  $('save-config-btn').addEventListener('click', saveConfig);
  $('create-menu-btn').addEventListener('click', createMenu);
  $('change-pw-form').addEventListener('submit', changePw);
  $('new-pw').addEventListener('blur', validatePwFields);
  $('new-pw2').addEventListener('blur', validatePwFields);
  $('new-pw').addEventListener('input', function () {
    if ($('new-pw-err').textContent) validatePwFields();
  });
  $('new-pw2').addEventListener('input', function () {
    if ($('new-pw2-err').textContent) validatePwFields();
  });
  $('verify-btn').addEventListener('click', testVerification);
  $('refresh-health-btn').addEventListener('click', refreshHealth);
  $('monitor-level').addEventListener('change', renderMonitorEvents);
  $('test-alert-btn').addEventListener('click', testAlert);
}

function init() {
  bindEvents();
  if (token) {
    testToken().then(function (ok) {
      if (ok) showApp();
      else { token = ''; sessionStorage.removeItem('admin_token'); setLoggedOut(); }
    });
  } else {
    setLoggedOut();
  }
}

init();
})();
</script>
</body>
</html>
"##;

/// 返回管理后台 HTML，版本号从 Cargo.toml 自动获取
pub fn admin_html() -> String {
    let version = concat!("v", env!("CARGO_PKG_VERSION"));
    ADMIN_HTML.replace("__VERSION__", version)
}

#[cfg(test)]
mod tests {
    use super::ADMIN_HTML;

    #[test]
    fn api_values_are_not_interpolated_into_html_or_inline_handlers() {
        assert!(
            !ADMIN_HTML.contains("innerHTML"),
            "admin UI must build dynamic content with safe DOM APIs"
        );
        for unsafe_fragment in [
            "${c.openid}",
            "${c.code}",
            "${u.openid}",
            "${u.nickname}",
            "' + d.message + '",
            "' + e.message + '",
            "onclick=\"viewUserCodes('${u.openid}')\"",
        ] {
            assert!(
                !ADMIN_HTML.contains(unsafe_fragment),
                "admin UI contains an unsafe dynamic HTML fragment: {unsafe_fragment}"
            );
        }

        assert!(ADMIN_HTML.contains(".addEventListener('click',"));
        assert!(ADMIN_HTML.contains("textContent = d.message"));
    }

    #[test]
    fn admin_jwt_uses_session_scoped_storage() {
        assert!(!ADMIN_HTML.contains("localStorage"));
        assert!(ADMIN_HTML.contains("sessionStorage.getItem('admin_token')"));
        assert!(ADMIN_HTML.contains("sessionStorage.setItem('admin_token', token)"));
        assert!(ADMIN_HTML.contains("sessionStorage.removeItem('admin_token')"));
    }
}
