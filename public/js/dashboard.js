/* ============================================================
   TikTok Downloader API — Dashboard JS
   ============================================================ */

"use strict";

// ============================================================
// STATE
// ============================================================
const state = {
  user: null,
  activeSection: "overview",
  apiKeys: [],
  historyPage: 1,
  historyTotal: 0,
  historyPerPage: 20,
};

// ============================================================
// SECTION META (page header copy)
// ============================================================
const SECTION_META = {
  overview:   { kicker: "Dashboard User", title: "Overview",           subtitle: "Ringkasan akun, metrik penggunaan API, dan status server saat ini." },
  "api-keys": { kicker: "Dashboard User", title: "API Keys",           subtitle: "Buat dan kelola kunci API akun Anda." },
  history:    { kicker: "Dashboard User", title: "Request History",     subtitle: "Riwayat semua request yang menggunakan API Key Anda." },
  docs:       { kicker: "Dashboard User", title: "API Documentation",   subtitle: "Panduan integrasi dan contoh penggunaan endpoint." },
  playground: { kicker: "Dashboard User", title: "API Playground",      subtitle: "Uji endpoint langsung dari dashboard." },
  profile:    { kicker: "Dashboard User", title: "My Profile",          subtitle: "Lihat dan perbarui informasi akun Anda." },
  security:   { kicker: "Dashboard User", title: "Security",            subtitle: "Kelola keamanan dan password akun Anda." },
  support:    { kicker: "Dashboard User", title: "Help & Support",      subtitle: "FAQ dan pengiriman laporan kendala." },
};

// ============================================================
// HELPERS
// ============================================================
function getToken() {
  try { return sessionStorage.getItem("token"); } catch (e) { return null; }
}

function redirectToLogin() {
  try { sessionStorage.removeItem("token"); } catch (e) {}
  window.location.replace("/login.html");
}

function authHeaders() {
  return { "Authorization": "Bearer " + getToken(), "Content-Type": "application/json" };
}

function setGlobalBanner(type, text) {
  const el = document.getElementById("globalStatus");
  const tx = document.getElementById("globalStatusText");
  if (!el || !tx) return;
  if (!text) { el.hidden = true; delete el.dataset.state; tx.textContent = ""; return; }
  el.hidden = false;
  el.dataset.state = type;
  tx.textContent = text;
}

function setFormStatus(id, type, text) {
  const el = document.getElementById(id);
  if (!el) return;
  if (!text) { el.hidden = true; delete el.dataset.state; el.textContent = ""; return; }
  el.hidden = false;
  el.dataset.state = type;
  el.textContent = text;
}

function statusPillHtml(code) {
  const n = Number(code);
  let cls = "status-pill";
  if (n >= 200 && n < 300) cls += " status-pill--2xx";
  else if (n >= 400 && n < 500) cls += " status-pill--4xx";
  else if (n >= 500) cls += " status-pill--5xx";
  return `<span class="${cls}">${code}</span>`;
}

function formatDate(str) {
  if (!str) return "-";
  try {
    return new Date(str.replace(" ", "T")).toLocaleString("id-ID", {
      year: "numeric", month: "short", day: "numeric",
      hour: "2-digit", minute: "2-digit"
    });
  } catch (e) { return str; }
}

// ============================================================
// MOBILE MENU
// ============================================================
function closeMobileMenu() {
  const sb = document.getElementById("sidebarNav");
  const mt = document.getElementById("menuToggle");
  if (sb) sb.classList.remove("is-open");
  if (mt) mt.setAttribute("aria-expanded", "false");
}

function initMobileMenu() {
  const sb = document.getElementById("sidebarNav");
  const mt = document.getElementById("menuToggle");
  if (!sb || !mt) return;
  mt.addEventListener("click", () => {
    const open = sb.classList.toggle("is-open");
    mt.setAttribute("aria-expanded", String(open));
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && sb.classList.contains("is-open")) {
      closeMobileMenu(); mt.focus();
    }
  });
}

// ============================================================
// SECTION SWITCHING
// ============================================================
const ALL_SECTIONS = ["overview", "api-keys", "history", "docs", "playground", "profile", "security", "support"];

function switchSection(key) {
  if (!ALL_SECTIONS.includes(key)) return;
  state.activeSection = key;

  // Nav active state
  document.querySelectorAll("[data-section]").forEach((btn) => {
    btn.getAttribute("data-section") === key
      ? btn.setAttribute("aria-current", "page")
      : btn.removeAttribute("aria-current");
  });

  // Show/hide views
  ALL_SECTIONS.forEach((s) => {
    const el = document.getElementById("view-" + s);
    if (el) el.hidden = s !== key;
  });

  // Page header
  const meta = SECTION_META[key];
  if (meta) {
    el("viewKicker").textContent   = meta.kicker;
    el("viewTitle").textContent    = meta.title;
    el("viewSubtitle").textContent = meta.subtitle;
  }

  // Header refresh button — only on overview
  const headerActions = document.getElementById("headerActions");
  if (headerActions) {
    document.getElementById("refreshOverviewBtn").style.display =
      key === "overview" ? "" : "none";
  }

  setGlobalBanner("", "");
  closeMobileMenu();

  // Load data for section
  if (key === "api-keys") loadApiKeys();
  if (key === "history")  loadHistory(1);
  if (key === "profile")  renderProfile();
}

function el(id) {
  return document.getElementById(id) || { textContent: "", hidden: false };
}

// ============================================================
// OVERVIEW
// ============================================================
async function loadOverview() {
  if (!getToken()) return redirectToLogin();

  const btn = document.getElementById("refreshOverviewBtn");
  if (btn) { btn.disabled = true; btn.textContent = "Memuat..."; }
  setGlobalBanner("loading", "Memuat data akun...");

  try {
    const res = await fetch("/api/user/overview", { headers: authHeaders() });
    if (res.status === 401) return redirectToLogin();
    const data = await res.json();
    if (!data.success) { setGlobalBanner("error", data.message || "Gagal memuat overview."); return; }

    state.user = data.user;

    // Sidebar
    if (data.user) {
      el("sidebarUsername").textContent = data.user.username;
      el("sidebarEmail").textContent    = data.user.email;
    }

    // Metrics
    if (data.metrics) {
      el("metricTotal").textContent   = data.metrics.total_requests.toLocaleString("id-ID");
      el("metricSuccess").textContent = data.metrics.successful_requests.toLocaleString("id-ID");
      el("metricFailed").textContent  = data.metrics.failed_requests.toLocaleString("id-ID");
      el("metricKeys").textContent    = data.metrics.active_api_keys.toLocaleString("id-ID");
    }

    // Recent activity
    renderRecentActivity(data.recent_activity || []);

    // Chart (placeholder with mock bars since metrics_ready = false)
    renderChart([]);

    setGlobalBanner("", "");
  } catch (e) {
    setGlobalBanner("error", "Tidak dapat terhubung ke server.");
  } finally {
    if (btn) { btn.disabled = false; btn.textContent = "Muat Ulang Data"; }
  }
}

function renderChart(data) {
  const area = document.getElementById("chartArea");
  if (!area) return;
  area.innerHTML = "";

  const days = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
  const values = data.length === 7 ? data : [0, 0, 0, 0, 0, 0, 0];
  const max = Math.max(...values, 1);

  if (values.every(v => v === 0)) {
    area.innerHTML = `<div class="chart-empty"><p style="margin:0;font-weight:700">Belum ada data penggunaan</p><p style="margin:4px 0 0;font-size:0.8125rem">Grafik akan terisi setelah API Key pertama digunakan.</p></div>`;
    return;
  }

  const wrap = document.createElement("div");
  wrap.className = "chart-bars";
  values.forEach((v, i) => {
    const pct = Math.round((v / max) * 100);
    const col = document.createElement("div");
    col.className = "chart-bar-col";
    col.innerHTML = `<div class="chart-bar" style="height:${pct}%" title="${v} request"></div><span class="chart-bar-label">${days[i]}</span>`;
    wrap.appendChild(col);
  });
  area.appendChild(wrap);
}

function renderRecentActivity(items) {
  const empty = document.getElementById("activityEmpty");
  const wrap  = document.getElementById("activityTableWrap");
  const tbody = document.getElementById("activityTableBody");
  if (!empty || !wrap || !tbody) return;
  tbody.innerHTML = "";

  if (!items.length) {
    empty.hidden = false; wrap.hidden = true; return;
  }
  items.slice(0, 5).forEach((row) => {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>${formatDate(row.timestamp || row.created_at)}</td>
      <td><code>${row.endpoint}</code></td>
      <td>${statusPillHtml(row.status || row.http_status)}</td>
      <td>${row.duration_ms != null ? row.duration_ms + " ms" : "-"}</td>
      <td>${row.summary || "-"}</td>`;
    tbody.appendChild(tr);
  });
  empty.hidden = true; wrap.hidden = false;
}

// ============================================================
// SERVER HEALTH
// ============================================================
async function checkServerHealth() {
  const markEl   = document.getElementById("serverMark");
  const statusEl = document.getElementById("serverStatusText");
  const verEl    = document.getElementById("serverVersion");
  const latEl    = document.getElementById("serverLatency");
  const checkedEl= document.getElementById("serverCheckedAt");
  const btn      = document.getElementById("refreshHealthBtn");

  if (btn) { btn.disabled = true; btn.textContent = "Memeriksa..."; }
  if (statusEl) statusEl.textContent = "Memeriksa...";

  const t0 = performance.now();
  try {
    const res = await fetch("/api/health");
    const ms = Math.round(performance.now() - t0);
    const data = await res.json();
    const ok = res.ok && data.success;
    if (markEl)   markEl.setAttribute("data-online", ok ? "true" : "false");
    if (statusEl) statusEl.textContent = ok ? "Online" : "Gangguan";
    if (verEl)    verEl.textContent    = data.version || "-";
    if (latEl)    latEl.textContent    = ms + " ms";
    if (checkedEl) checkedEl.textContent = new Date().toLocaleTimeString("id-ID");
  } catch (e) {
    if (markEl)   markEl.setAttribute("data-online", "false");
    if (statusEl) statusEl.textContent = "Offline";
    if (latEl)    latEl.textContent    = "-";
  } finally {
    if (btn) { btn.disabled = false; btn.textContent = "Cek Status"; }
  }
}

// ============================================================
// API KEYS
// ============================================================
async function loadApiKeys() {
  const loading  = document.getElementById("keysLoading");
  const empty    = document.getElementById("keysEmpty");
  const wrap     = document.getElementById("keysTableWrap");
  const tbody    = document.getElementById("keysTableBody");
  if (!tbody) return;

  if (loading) loading.hidden = false;
  if (empty)   empty.hidden   = true;
  if (wrap)    wrap.hidden    = true;

  try {
    const res = await fetch("/api/user/api-keys", { headers: authHeaders() });
    if (res.status === 401) return redirectToLogin();
    const data = await res.json();

    if (loading) loading.hidden = true;

    if (!data.success || !data.data.length) {
      if (empty) empty.hidden = false; return;
    }

    state.apiKeys = data.data;
    renderKeysTable(data.data, tbody);
    if (wrap) wrap.hidden = false;
  } catch (e) {
    if (loading) { loading.querySelector(".empty-box-title").textContent = "Gagal memuat API Keys."; }
  }
}

function renderKeysTable(keys, tbody) {
  tbody.innerHTML = "";
  keys.forEach((k) => {
    const tr = document.createElement("tr");
    const activePill = k.is_active
      ? '<span class="status-pill status-pill--on">Aktif</span>'
      : '<span class="status-pill status-pill--off">Nonaktif</span>';
    tr.innerHTML = `
      <td>${escHtml(k.label)}</td>
      <td><code>${k.key_prefix}...</code></td>
      <td>${activePill}</td>
      <td>${formatDate(k.created_at)}</td>
      <td>${k.last_used_at ? formatDate(k.last_used_at) : "<span style='color:var(--text-secondary)'>Belum dipakai</span>"}</td>
      <td>
        <div style="display:flex;gap:6px;flex-wrap:wrap">
          <button class="btn btn-secondary btn-sm" data-action="toggle" data-id="${k.id}" data-active="${k.is_active}">
            ${k.is_active ? "Nonaktifkan" : "Aktifkan"}
          </button>
          <button class="btn btn-danger btn-sm" data-action="delete" data-id="${k.id}" data-label="${escHtml(k.label)}">Hapus</button>
        </div>
      </td>`;
    tbody.appendChild(tr);
  });

  // Event delegation
  tbody.onclick = async (e) => {
    const btn = e.target.closest("[data-action]");
    if (!btn) return;
    const { action, id, active, label } = btn.dataset;

    if (action === "toggle") {
      const nowActive = active === "true";
      btn.disabled = true;
      try {
        const res = await fetch(`/api/user/api-keys/${id}`, {
          method: "PATCH",
          headers: authHeaders(),
          body: JSON.stringify({ is_active: !nowActive }),
        });
        const d = await res.json();
        if (d.success) loadApiKeys();
        else setGlobalBanner("error", d.message);
      } catch (e) { setGlobalBanner("error", "Gagal mengubah status key."); }
    }

    if (action === "delete") {
      openConfirm(
        `Hapus API Key "${label}"?`,
        "Key yang dihapus tidak dapat dipulihkan.",
        async () => {
          try {
            const res = await fetch(`/api/user/api-keys/${id}`, {
              method: "DELETE", headers: authHeaders(),
            });
            const d = await res.json();
            if (d.success) loadApiKeys();
            else setGlobalBanner("error", d.message);
          } catch (e) { setGlobalBanner("error", "Gagal menghapus key."); }
        }
      );
    }
  };
}

async function generateApiKey() {
  const labelInput = document.getElementById("apiKeyLabel");
  const banner     = document.getElementById("newKeyBanner");
  const keyVal     = document.getElementById("newKeyValue");
  const btn        = document.getElementById("generateKeyBtn");
  if (!labelInput || !banner || !keyVal || !btn) return;

  const label = labelInput.value.trim();
  if (!label) { setGlobalBanner("error", "Isi label API Key terlebih dahulu."); return; }

  btn.disabled = true; btn.textContent = "Membuat...";
  banner.hidden = true;

  try {
    const res = await fetch("/api/user/api-keys", {
      method: "POST",
      headers: authHeaders(),
      body: JSON.stringify({ label }),
    });
    if (res.status === 401) return redirectToLogin();
    const data = await res.json();

    if (data.success) {
      keyVal.textContent = data.key;
      banner.hidden = false;
      labelInput.value = "";
      loadApiKeys();
      setGlobalBanner("success", "API Key berhasil dibuat. Salin sekarang!");
    } else {
      setGlobalBanner("error", data.message || "Gagal membuat API Key.");
    }
  } catch (e) {
    setGlobalBanner("error", "Tidak dapat terhubung ke server.");
  } finally {
    btn.disabled = false; btn.textContent = "Generate Key";
  }
}

function copyApiKey() {
  const val = document.getElementById("newKeyValue");
  if (!val) return;
  navigator.clipboard.writeText(val.textContent).then(() => {
    const btn = document.getElementById("copyKeyBtn");
    if (btn) { btn.textContent = "Tersalin!"; setTimeout(() => btn.textContent = "Salin", 2000); }
  });
}

// ============================================================
// REQUEST HISTORY
// ============================================================
async function loadHistory(page = 1) {
  const loading  = document.getElementById("historyLoading");
  const empty    = document.getElementById("historyEmpty");
  const wrap     = document.getElementById("historyTableWrap");
  const tbody    = document.getElementById("historyTableBody");
  const paging   = document.getElementById("historyPagination");
  if (!tbody) return;

  if (loading) loading.hidden = false;
  if (empty)   empty.hidden   = true;
  if (wrap)    wrap.hidden    = true;
  if (paging)  paging.hidden  = true;

  state.historyPage = page;

  try {
    const qs = new URLSearchParams({ page, per_page: state.historyPerPage });
    const res = await fetch(`/api/user/request-history?${qs}`, { headers: authHeaders() });
    if (res.status === 401) return redirectToLogin();
    const data = await res.json();

    if (loading) loading.hidden = true;

    if (!data.success || !data.data.length) {
      if (empty) empty.hidden = false; return;
    }

    tbody.innerHTML = "";
    data.data.forEach((row) => {
      const tr = document.createElement("tr");
      tr.innerHTML = `
        <td>${formatDate(row.created_at)}</td>
        <td><code>${escHtml(row.endpoint)}</code></td>
        <td>${statusPillHtml(row.http_status)}</td>
        <td>${row.duration_ms} ms</td>
        <td>${escHtml(row.summary || "-")}</td>`;
      tbody.appendChild(tr);
    });
    if (wrap) wrap.hidden = false;

    // Pagination
    if (data.pagination && data.pagination.total_pages > 1) {
      renderPagination(data.pagination);
    }
  } catch (e) {
    if (loading) {
      const t = loading.querySelector(".empty-box-title");
      if (t) t.textContent = "Gagal memuat riwayat.";
    }
  }
}

function renderPagination(p) {
  const paging = document.getElementById("historyPagination");
  if (!paging) return;
  paging.innerHTML = "";

  const prev = document.createElement("button");
  prev.className = "page-btn";
  prev.textContent = "← Sebelumnya";
  prev.disabled = p.page <= 1;
  prev.onclick = () => loadHistory(p.page - 1);
  paging.appendChild(prev);

  const info = document.createElement("span");
  info.className = "page-info";
  info.textContent = `Halaman ${p.page} dari ${p.total_pages} (${p.total} total)`;
  paging.appendChild(info);

  const next = document.createElement("button");
  next.className = "page-btn";
  next.textContent = "Berikutnya →";
  next.disabled = p.page >= p.total_pages;
  next.onclick = () => loadHistory(p.page + 1);
  paging.appendChild(next);

  paging.hidden = false;
}

// ============================================================
// PROFILE
// ============================================================
function renderProfile() {
  if (!state.user) return;
  el("profileUsername").textContent = state.user.username || "-";
  el("profileEmail").textContent    = state.user.email    || "-";
  el("profileRole").textContent     = state.user.role     || "-";
  el("profileId").textContent       = state.user.id       || "-";

  const usernameInput = document.getElementById("newUsernameInput");
  if (usernameInput) usernameInput.value = state.user.username || "";
}

async function saveUsername() {
  const input = document.getElementById("newUsernameInput");
  const btn   = document.getElementById("saveUsernameBtn");
  if (!input || !btn) return;

  const username = input.value.trim();
  if (username.length < 3 || username.length > 50) {
    setFormStatus("usernameStatus", "error", "Username harus 3-50 karakter."); return;
  }

  btn.disabled = true; btn.textContent = "Menyimpan...";
  setFormStatus("usernameStatus", "", "");

  try {
    const res = await fetch("/api/user/profile/username", {
      method: "PATCH",
      headers: authHeaders(),
      body: JSON.stringify({ username }),
    });
    if (res.status === 401) return redirectToLogin();
    const data = await res.json();

    if (data.success) {
      if (state.user) state.user.username = data.username;
      el("sidebarUsername").textContent = data.username;
      el("profileUsername").textContent = data.username;
      setFormStatus("usernameStatus", "success", "Username berhasil diperbarui.");
    } else {
      setFormStatus("usernameStatus", "error", data.message || "Gagal memperbarui username.");
    }
  } catch (e) {
    setFormStatus("usernameStatus", "error", "Tidak dapat terhubung ke server.");
  } finally {
    btn.disabled = false; btn.textContent = "Simpan Username";
  }
}

// ============================================================
// SECURITY — CHANGE PASSWORD
// ============================================================
async function changePassword() {
  const cur  = document.getElementById("currentPassword");
  const nw   = document.getElementById("newPassword");
  const conf = document.getElementById("confirmPassword");
  const btn  = document.getElementById("changePasswordBtn");
  if (!cur || !nw || !conf || !btn) return;

  if (!cur.value)  { setFormStatus("passwordStatus", "error", "Masukkan password saat ini."); return; }
  if (nw.value.length < 8) { setFormStatus("passwordStatus", "error", "Password baru minimal 8 karakter."); return; }
  if (nw.value !== conf.value) { setFormStatus("passwordStatus", "error", "Konfirmasi password tidak cocok."); return; }

  btn.disabled = true; btn.textContent = "Menyimpan...";
  setFormStatus("passwordStatus", "", "");

  try {
    const res = await fetch("/api/user/security/change-password", {
      method: "POST",
      headers: authHeaders(),
      body: JSON.stringify({ current_password: cur.value, new_password: nw.value }),
    });
    if (res.status === 401 && (await res.json()).message?.includes("lama")) {
      setFormStatus("passwordStatus", "error", "Password saat ini salah."); return;
    }
    if (res.status === 401) return redirectToLogin();
    const data = await res.json();

    if (data.success) {
      setFormStatus("passwordStatus", "success", data.message);
      cur.value = ""; nw.value = ""; conf.value = "";
      setTimeout(redirectToLogin, 2500);
    } else {
      setFormStatus("passwordStatus", "error", data.message || "Gagal mengganti password.");
    }
  } catch (e) {
    setFormStatus("passwordStatus", "error", "Tidak dapat terhubung ke server.");
  } finally {
    btn.disabled = false; btn.textContent = "Ganti Password";
  }
}

// ============================================================
// API DOCUMENTATION — CODE TABS
// ============================================================
function initDocsTabs() {
  document.querySelectorAll(".code-tab-header").forEach((header) => {
    header.addEventListener("click", (e) => {
      const btn = e.target.closest(".code-tab-btn");
      if (!btn) return;
      const tab = btn.dataset.tab;
      const container = header.closest(".code-tabs");
      if (!container) return;

      container.querySelectorAll(".code-tab-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");

      container.querySelectorAll(".code-block").forEach((block) => {
        block.hidden = block.id !== "codeTab-" + tab;
      });
    });
  });
}

// ============================================================
// API PLAYGROUND
// ============================================================
function initPlayground() {
  const endpointSel = document.getElementById("pgEndpoint");
  const urlWrap     = document.getElementById("pgUrlFieldWrap");
  if (!endpointSel || !urlWrap) return;

  endpointSel.addEventListener("change", () => {
    urlWrap.style.display = endpointSel.value === "/api/download" ? "" : "none";
  });
  urlWrap.style.display = endpointSel.value === "/api/download" ? "" : "none";

  document.getElementById("pgSendBtn")?.addEventListener("click", sendPlaygroundRequest);
  document.getElementById("pgClearBtn")?.addEventListener("click", () => {
    document.getElementById("pgTiktokUrl").value = "";
    document.getElementById("pgResponseBody").textContent = 'Tekan "Kirim Request" untuk melihat respons.';
    document.getElementById("pgResponseMeta").textContent = "Belum ada request.";
    const badge = document.getElementById("pgStatusBadge");
    if (badge) badge.hidden = true;
  });
}

async function sendPlaygroundRequest() {
  const endpoint = document.getElementById("pgEndpoint")?.value;
  const tiktokUrl= document.getElementById("pgTiktokUrl")?.value?.trim();
  const bodyEl   = document.getElementById("pgResponseBody");
  const metaEl   = document.getElementById("pgResponseMeta");
  const badge    = document.getElementById("pgStatusBadge");
  const btn      = document.getElementById("pgSendBtn");
  if (!bodyEl || !btn) return;

  if (endpoint === "/api/download" && !tiktokUrl) {
    bodyEl.textContent = "Masukkan URL TikTok terlebih dahulu."; return;
  }

  btn.disabled = true; btn.textContent = "Mengirim...";
  bodyEl.textContent = "Mengirim request...";
  if (badge) badge.hidden = true;

  const url = endpoint === "/api/download"
    ? `/api/download?url=${encodeURIComponent(tiktokUrl)}`
    : endpoint;

  const t0 = performance.now();
  try {
    const res = await fetch(url, {
      headers: { "Authorization": "Bearer " + getToken() }
    });
    const ms = Math.round(performance.now() - t0);

    if (metaEl) metaEl.textContent = `HTTP ${res.status} · ${ms} ms`;
    if (badge) {
      badge.hidden = false;
      badge.textContent = res.status;
      badge.className = "http-badge";
      if (res.status >= 200 && res.status < 300) badge.classList.add("http-get");
      else if (res.status >= 400 && res.status < 500) badge.classList.add("http-delete");
      else badge.classList.add("http-delete");
    }

    const ct = res.headers.get("content-type") || "";
    if (ct.includes("video")) {
      bodyEl.textContent = `✅ Video MP4 diterima (${res.status})\nUnduhan otomatis dimulai...`;
      const blob = await res.blob();
      const link = document.createElement("a");
      link.href = URL.createObjectURL(blob);
      link.download = "tiktok_video.mp4";
      link.click();
    } else {
      const text = await res.text();
      try {
        bodyEl.textContent = JSON.stringify(JSON.parse(text), null, 2);
      } catch {
        bodyEl.textContent = text;
      }
    }
  } catch (e) {
    bodyEl.textContent = `Error: ${e.message}`;
    if (metaEl) metaEl.textContent = "Request gagal.";
  } finally {
    btn.disabled = false; btn.textContent = "Kirim Request";
  }
}

// ============================================================
// HELP & SUPPORT (mock submit)
// ============================================================
function initSupport() {
  document.getElementById("submitTicketBtn")?.addEventListener("click", () => {
    const subject = document.getElementById("ticketSubject")?.value?.trim();
    const message = document.getElementById("ticketMessage")?.value?.trim();
    if (!subject || !message) {
      setFormStatus("ticketStatus", "error", "Isi subjek dan pesan terlebih dahulu."); return;
    }
    setFormStatus("ticketStatus", "success", "Laporan diterima. Tim kami akan merespons dalam 1-3 hari kerja.");
    document.getElementById("ticketSubject").value = "";
    document.getElementById("ticketMessage").value = "";
  });
}

// ============================================================
// CONFIRM MODAL
// ============================================================
let confirmCallback = null;

function openConfirm(title, body, cb) {
  const modal = document.getElementById("confirmModal");
  if (!modal) { cb(); return; }
  document.getElementById("confirmModalTitle").textContent = title;
  document.getElementById("confirmModalBody").textContent  = body;
  confirmCallback = cb;
  modal.hidden = false;
}

function initModal() {
  document.getElementById("confirmModalCancel")?.addEventListener("click", () => {
    document.getElementById("confirmModal").hidden = true;
    confirmCallback = null;
  });
  document.getElementById("confirmModalOk")?.addEventListener("click", () => {
    document.getElementById("confirmModal").hidden = true;
    if (confirmCallback) { confirmCallback(); confirmCallback = null; }
  });
}

// ============================================================
// UTILITY
// ============================================================
function escHtml(str) {
  return String(str)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;")
    .replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

// ============================================================
// INIT
// ============================================================
function initDashboard() {
  if (!getToken()) return redirectToLogin();

  initMobileMenu();
  initModal();
  initDocsTabs();
  initPlayground();
  initSupport();

  // Nav buttons
  document.querySelectorAll("[data-section]").forEach((btn) => {
    btn.addEventListener("click", () => switchSection(btn.getAttribute("data-section")));
  });

  // Logout
  document.getElementById("logoutBtn")?.addEventListener("click", redirectToLogin);

  // Overview refresh
  document.getElementById("refreshOverviewBtn")?.addEventListener("click", () => {
    loadOverview(); checkServerHealth();
  });

  // Health check button
  document.getElementById("refreshHealthBtn")?.addEventListener("click", checkServerHealth);

  // API Keys
  document.getElementById("generateKeyBtn")?.addEventListener("click", generateApiKey);
  document.getElementById("copyKeyBtn")?.addEventListener("click", copyApiKey);
  document.getElementById("refreshKeysBtn")?.addEventListener("click", loadApiKeys);

  // History
  document.getElementById("refreshHistoryBtn")?.addEventListener("click", () => loadHistory(1));

  // Profile
  document.getElementById("saveUsernameBtn")?.addEventListener("click", saveUsername);

  // Security
  document.getElementById("changePasswordBtn")?.addEventListener("click", changePassword);

  // Initial load
  loadOverview();
  checkServerHealth();
}

initDashboard();
