/* Landing page interactions for TikTok Downloader API */
(function () {
  "use strict";

  const origin =
    window.location.origin && window.location.origin !== "null"
      ? window.location.origin
      : "http://localhost:3000";

  // ------------------------------------------------------------------
  // Mobile menu toggle (accessible, closes with Escape & link click)
  // ------------------------------------------------------------------
  const menuToggle = document.getElementById("menuToggle");
  const primaryNav = document.getElementById("primaryNav");

  function setMenuOpen(open) {
    if (!menuToggle || !primaryNav) return;
    menuToggle.setAttribute("aria-expanded", String(open));
    primaryNav.classList.toggle("is-open", open);
  }

  if (menuToggle && primaryNav) {
    menuToggle.addEventListener("click", function () {
      const expanded = menuToggle.getAttribute("aria-expanded") === "true";
      setMenuOpen(!expanded);
    });

    primaryNav.querySelectorAll("a").forEach(function (link) {
      link.addEventListener("click", function () {
        setMenuOpen(false);
      });
    });

    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape" && menuToggle.getAttribute("aria-expanded") === "true") {
        setMenuOpen(false);
        menuToggle.focus();
      }
    });
  }

  // ------------------------------------------------------------------
  // Populate dynamic origin and code snippets
  // ------------------------------------------------------------------
  const baseUrlDisplay = document.getElementById("baseUrlDisplay");
  if (baseUrlDisplay) {
    baseUrlDisplay.value = origin + "/api/health";
  }

  const originLabel = document.getElementById("originLabel");
  if (originLabel) {
    originLabel.textContent = origin;
  }

  const sampleVideo = "https://www.tiktok.com/@username/video/7000000000000000000";
  const encodedSample = encodeURIComponent(sampleVideo);

  const snippets = {
    curl:
      "# Cek status server\n" +
      "curl -s \"" + origin + "/api/health\"\n\n" +
      "# Unduh video TikTok ke file lokal\n" +
      "curl -fSL -o tiktok-video.mp4 \\\n" +
      "  \"" + origin + "/api/download?url=" + encodedSample + "\"",
    js:
      "const targetUrl = \"" + sampleVideo + "\";\n" +
      "const apiUrl = new URL(\"/api/download\", \"" + origin + "\");\n" +
      "apiUrl.searchParams.set(\"url\", targetUrl);\n\n" +
      "const res = await fetch(apiUrl);\n" +
      "if (!res.ok) {\n" +
      "  throw new Error(await res.text());\n" +
      "}\n\n" +
      "const blob = await res.blob();\n" +
      "const link = document.createElement(\"a\");\n" +
      "link.href = URL.createObjectURL(blob);\n" +
      "link.download = \"tiktok-video.mp4\";\n" +
      "link.click();\n" +
      "URL.revokeObjectURL(link.href);",
    rust:
      "use std::fs;\n\n" +
      "let client = reqwest::Client::new();\n" +
      "let res = client\n" +
      "    .get(\"" + origin + "/api/download\")\n" +
      "    .query(&[(\"url\", \"" + sampleVideo + "\")])\n" +
      "    .send()\n" +
      "    .await?\n" +
      "    .error_for_status()?;\n\n" +
      "let bytes = res.bytes().await?;\n" +
      "fs::write(\"tiktok-video.mp4\", &bytes)?;"
  };

  const snippetCurl = document.getElementById("snippetCurl");
  const snippetJs = document.getElementById("snippetJs");
  const snippetRust = document.getElementById("snippetRust");
  if (snippetCurl) snippetCurl.textContent = snippets.curl;
  if (snippetJs) snippetJs.textContent = snippets.js;
  if (snippetRust) snippetRust.textContent = snippets.rust;

  // ------------------------------------------------------------------
  // Accessible ARIA tab groups (supports Click + Arrow/Home/End keys)
  // ------------------------------------------------------------------
  function initTabs(tablistSelector) {
    document.querySelectorAll(tablistSelector).forEach(function (tablist) {
      const tabs = Array.from(tablist.querySelectorAll('[role="tab"]'));

      function activateTab(nextTab, moveFocus) {
        tabs.forEach(function (tab) {
          const selected = tab === nextTab;
          tab.setAttribute("aria-selected", String(selected));
          tab.tabIndex = selected ? 0 : -1;
          const panelId = tab.getAttribute("aria-controls");
          const panel = panelId ? document.getElementById(panelId) : null;
          if (panel) panel.hidden = !selected;
        });
        if (moveFocus) nextTab.focus();
      }

      tabs.forEach(function (tab, index) {
        tab.addEventListener("click", function () {
          activateTab(tab, false);
        });

        tab.addEventListener("keydown", function (event) {
          let targetIndex = null;
          if (event.key === "ArrowRight") targetIndex = (index + 1) % tabs.length;
          else if (event.key === "ArrowLeft") targetIndex = (index - 1 + tabs.length) % tabs.length;
          else if (event.key === "Home") targetIndex = 0;
          else if (event.key === "End") targetIndex = tabs.length - 1;

          if (targetIndex !== null) {
            event.preventDefault();
            activateTab(tabs[targetIndex], true);
          }
        });
      });
    });
  }

  initTabs('[role="tablist"]');

  // ------------------------------------------------------------------
  // Clipboard helper with graceful fallback
  // ------------------------------------------------------------------
  function copyText(text, button, defaultLabel) {
    const feedback = document.getElementById("copyFeedback");

    function announce(label, message) {
      button.textContent = label;
      if (feedback) feedback.textContent = message;
      window.setTimeout(function () {
        button.textContent = defaultLabel;
      }, 1800);
    }

    if (navigator.clipboard && window.isSecureContext) {
      navigator.clipboard
        .writeText(text)
        .then(function () {
          announce("Tersalin", "Teks berhasil disalin ke clipboard.");
        })
        .catch(function () {
          announce("Gagal", "Gagal menyalin otomatis. Pilih teks dan salin manual.");
        });
      return;
    }

    const temp = document.createElement("textarea");
    temp.value = text;
    temp.setAttribute("readonly", "");
    temp.style.position = "fixed";
    temp.style.left = "-9999px";
    document.body.appendChild(temp);
    temp.select();
    try {
      const ok = document.execCommand("copy");
      announce(
        ok ? "Tersalin" : "Gagal",
        ok ? "Teks berhasil disalin ke clipboard." : "Gagal menyalin otomatis."
      );
    } catch (e) {
      announce("Gagal", "Gagal menyalin otomatis.");
    } finally {
      document.body.removeChild(temp);
    }
  }

  document.querySelectorAll("[data-copy-target]").forEach(function (button) {
    const defaultLabel = button.textContent.trim();
    button.addEventListener("click", function () {
      const targetId = button.getAttribute("data-copy-target");
      const input = targetId ? document.getElementById(targetId) : null;
      if (input && input.value) {
        copyText(input.value, button, defaultLabel);
      }
    });
  });

  const copyCodeBtn = document.getElementById("copyCodeBtn");
  if (copyCodeBtn) {
    const defaultLabel = copyCodeBtn.textContent.trim();
    copyCodeBtn.addEventListener("click", function () {
      const activePanel = document.querySelector(".code-panel:not([hidden]) code");
      if (activePanel && activePanel.textContent) {
        copyText(activePanel.textContent, copyCodeBtn, defaultLabel);
      }
    });
  }

  // ------------------------------------------------------------------
  // Live /api/health checker (idle -> loading -> ok / error)
  // ------------------------------------------------------------------
  const checkHealthBtn = document.getElementById("checkHealthBtn");
  const healthBox = document.getElementById("healthBox");

  function setHealthState(state, label, detail) {
    if (!healthBox) return;
    healthBox.setAttribute("data-state", state);
    const labelEl = document.createElement("p");
    labelEl.className = "health-label";
    labelEl.textContent = label;

    const detailEl = document.createElement("p");
    detailEl.className = "health-detail";
    detailEl.textContent = detail;

    healthBox.replaceChildren(labelEl, detailEl);
  }

  if (checkHealthBtn && healthBox) {
    checkHealthBtn.addEventListener("click", async function () {
      checkHealthBtn.disabled = true;
      checkHealthBtn.textContent = "Memeriksa...";
      setHealthState("loading", "Sedang memeriksa", "Mengirim permintaan GET ke /api/health.");

      try {
        const res = await fetch("/api/health", {
          headers: { Accept: "application/json" }
        });

        if (!res.ok) {
          setHealthState(
            "error",
            "Server merespons status " + res.status,
            "Pastikan layanan Axum berjalan dan dapat menerima permintaan pada /api/health."
          );
          return;
        }

        const data = await res.json();
        const version = data && data.version ? "v" + data.version : "versi tidak tersedia";
        const message = data && data.message ? data.message : "Respons JSON diterima.";
        setHealthState("ok", "Aktif (" + version + ")", message);
      } catch (err) {
        setHealthState(
          "error",
          "Tidak dapat menjangkau server",
          "Gagal menghubungi /api/health. Jalankan server API terlebih dahulu lalu coba lagi."
        );
      } finally {
        checkHealthBtn.disabled = false;
        checkHealthBtn.textContent = "Cek Status Server";
      }
    });
  }

  // ------------------------------------------------------------------
  // Interactive URL Validator (mirrors src/utils/validator.rs exactly)
  // ------------------------------------------------------------------
  const urlTesterForm = document.getElementById("urlTesterForm");
  const tiktokUrlInput = document.getElementById("tiktokUrlInput");
  const resetTesterBtn = document.getElementById("resetTesterBtn");
  const testerResult = document.getElementById("testerResult");
  const testerReadyBox = document.getElementById("testerReadyBox");
  const builtEndpointInput = document.getElementById("builtEndpointInput");
  const openDownloadLink = document.getElementById("openDownloadLink");

  function setTesterMessage(state, title, detail) {
    if (!testerResult) return;
    testerResult.setAttribute("data-state", state);

    const titleEl = document.createElement("p");
    titleEl.className = "tester-result-title";
    titleEl.textContent = title;

    const detailEl = document.createElement("p");
    detailEl.className = "tester-result-detail";
    detailEl.textContent = detail;

    testerResult.replaceChildren(titleEl, detailEl);
  }

  function validateTikTokUrl(raw) {
    const input = raw.trim();

    if (!input) {
      return { ok: false, error: "URL tidak boleh kosong." };
    }
    if (input.length > 2048) {
      return { ok: false, error: "URL terlalu panjang (maksimal 2.048 karakter)." };
    }

    let parsed;
    try {
      parsed = new URL(input);
    } catch (e) {
      return { ok: false, error: "Format URL tidak valid. Sertakan https:// di awal." };
    }

    if (parsed.protocol !== "https:") {
      return { ok: false, error: "URL harus menggunakan HTTPS." };
    }

    const host = parsed.hostname.toLowerCase();
    const validHost = host === "tiktok.com" || host.endsWith(".tiktok.com");
    if (!validHost) {
      return { ok: false, error: "Hanya URL TikTok yang diperbolehkan (tiktok.com atau *.tiktok.com)." };
    }

    if (!parsed.pathname.includes("/video/") && host === "www.tiktok.com") {
      return { ok: false, error: "URL pada www.tiktok.com harus mengarah ke halaman /video/." };
    }

    return { ok: true, url: parsed.toString() };
  }

  if (urlTesterForm && tiktokUrlInput) {
    urlTesterForm.addEventListener("submit", function (event) {
      event.preventDefault();
      const result = validateTikTokUrl(tiktokUrlInput.value);

      if (!result.ok) {
        setTesterMessage("error", "URL ditolak validasi", result.error);
        if (testerReadyBox) testerReadyBox.hidden = true;
        tiktokUrlInput.setAttribute("aria-invalid", "true");
        tiktokUrlInput.focus();
        return;
      }

      tiktokUrlInput.removeAttribute("aria-invalid");
      const endpoint = origin + "/api/download?url=" + encodeURIComponent(result.url);

      if (builtEndpointInput) builtEndpointInput.value = endpoint;
      if (openDownloadLink) openDownloadLink.href = "/api/download?url=" + encodeURIComponent(result.url);
      if (testerReadyBox) testerReadyBox.hidden = false;

      setTesterMessage(
        "valid",
        "URL lolos aturan validasi",
        "Tautan endpoint siap disalin atau dibuka. Keberhasilan unduhan akhir tetap bergantung pada ketersediaan video di CDN TikTok."
      );
    });
  }

  if (resetTesterBtn && tiktokUrlInput) {
    resetTesterBtn.addEventListener("click", function () {
      tiktokUrlInput.value = "";
      tiktokUrlInput.removeAttribute("aria-invalid");
      if (testerReadyBox) testerReadyBox.hidden = true;
      setTesterMessage(
        "empty",
        "Menunggu URL",
        "Tempelkan satu tautan video TikTok lalu tekan Validasi URL untuk memeriksa format dan membuat endpoint siap panggil."
      );
      tiktokUrlInput.focus();
    });
  }
})();
