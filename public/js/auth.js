function setStatus(element, state, text) {
    if (!element) {
        return;
    }

    if (!text) {
        element.textContent = "";
        delete element.dataset.state;
        return;
    }

    element.textContent = text;
    if (state) {
        element.dataset.state = state;
    } else {
        delete element.dataset.state;
    }
}

function setButtonLoading(button, isLoading, loadingLabel) {
    if (!button) {
        return;
    }

    const defaultLabel = button.dataset.defaultLabel || button.textContent.trim();
    if (!button.dataset.defaultLabel) {
        button.dataset.defaultLabel = defaultLabel;
    }

    button.disabled = isLoading;
    button.setAttribute("aria-busy", String(isLoading));
    button.textContent = isLoading ? loadingLabel : defaultLabel;
}

function initPasswordToggles() {
    const toggles = document.querySelectorAll("[data-toggle-password]");
    toggles.forEach((button) => {
        const targetId = button.getAttribute("data-toggle-password");
        const input = document.getElementById(targetId);
        if (!input) {
            return;
        }

        button.addEventListener("click", () => {
            const showPassword = input.type === "password";
            input.type = showPassword ? "text" : "password";
            button.setAttribute("aria-pressed", String(showPassword));
            button.setAttribute(
                "aria-label",
                showPassword ? "Sembunyikan password" : "Tampilkan password"
            );
        });
    });
}

initPasswordToggles();

// ================================
// LOGIN
// ================================

const loginForm = document.getElementById("loginForm");

if (loginForm) {
    const emailInput = document.getElementById("email");
    const passwordInput = document.getElementById("password");
    const submitButton = loginForm.querySelector('button[type="submit"]');
    const message = document.getElementById("message");
    const savedEmail = sessionStorage.getItem("verify_email");

    if (savedEmail && window.location.hash.includes("verify=1") && emailInput) {
        emailInput.value = savedEmail;
        setStatus(message, "success", "Email berhasil diverifikasi. Silakan masuk ke akun Anda.");
        sessionStorage.removeItem("verify_email");
    }

    loginForm.addEventListener("submit", async (event) => {
        event.preventDefault();

        const email = emailInput.value.trim();
        const password = passwordInput.value;
        const notice = document.getElementById("unverifiedNotice");

        if (notice) {
            notice.style.display = "none";
        }

        setStatus(message, "loading", "Memproses login...");
        setButtonLoading(submitButton, true, "Memproses...");

        try {
            const response = await fetch("/api/auth/login", {
                method: "POST",
                headers: {
                    "Content-Type": "application/json"
                },
                body: JSON.stringify({ email, password })
            });

            const result = await response.json();

            if (!response.ok) {
                setStatus(message, "error", "Login gagal: " + (result.message || "Periksa email dan password Anda."));

                if (response.status === 403 && result.message && result.message.includes("belum diverifikasi")) {
                    sessionStorage.setItem("verify_email", email);
                    if (notice) {
                        notice.style.display = "block";
                        notice.scrollIntoView({ behavior: "smooth", block: "nearest" });
                    }
                }
                return;
            }

            setStatus(message, "success", "Login berhasil. Mengalihkan ke dashboard...");

            sessionStorage.setItem("token", result.token);
            sessionStorage.removeItem("verify_email");

            setTimeout(() => {
                window.location.href = "/user/index.html";
            }, 1500);
        } catch (error) {
            setStatus(message, "error", "Gagal terhubung ke server. Periksa koneksi Anda dan coba lagi.");
        } finally {
            setButtonLoading(submitButton, false);
        }
    });
}

// ================================
// REGISTER
// ================================

const registerForm = document.getElementById("registerForm");

if (registerForm) {
    const usernameInput = document.getElementById("username");
    const emailInput = document.getElementById("email");
    const passwordInput = document.getElementById("password");
    const confirmPasswordInput = document.getElementById("confirmPassword");
    const submitButton = registerForm.querySelector('button[type="submit"]');
    const message = document.getElementById("message");

    if (confirmPasswordInput) {
        confirmPasswordInput.addEventListener("input", () => {
            confirmPasswordInput.removeAttribute("aria-invalid");
        });
    }

    registerForm.addEventListener("submit", async (event) => {
        event.preventDefault();

        const username = usernameInput.value.trim();
        const email = emailInput.value.trim();
        const password = passwordInput.value;
        const confirmPassword = confirmPasswordInput.value;

        if (password !== confirmPassword) {
            confirmPasswordInput.setAttribute("aria-invalid", "true");
            confirmPasswordInput.focus();
            setStatus(message, "error", "Konfirmasi password tidak cocok dengan password.");
            return;
        }

        confirmPasswordInput.removeAttribute("aria-invalid");
        setStatus(message, "loading", "Memproses pendaftaran...");
        setButtonLoading(submitButton, true, "Mendaftarkan...");

        try {
            const response = await fetch("/api/auth/register", {
                method: "POST",
                headers: {
                    "Content-Type": "application/json"
                },
                body: JSON.stringify({
                    username,
                    email,
                    password
                })
            });

            const result = await response.json();

            if (!response.ok) {
                setStatus(message, "error", "Registrasi gagal: " + (result.message || "Periksa kembali data yang dimasukkan."));

                if (result.message && result.message.includes("Akun dibuat")) {
                    sessionStorage.setItem("verify_email", email);
                    const verifyLink = document.createElement("a");
                    verifyLink.href = "/verify.html#verify=1";
                    verifyLink.className = "inline-link";
                    verifyLink.textContent = "Buka halaman verifikasi OTP";
                    message.appendChild(document.createTextNode(" "));
                    message.appendChild(verifyLink);
                }
                return;
            }

            sessionStorage.setItem("verify_email", email);
            setStatus(
                message,
                "success",
                "Registrasi berhasil. Kode OTP telah dikirim ke email Anda. Membuka halaman verifikasi..."
            );

            setTimeout(() => {
                window.location.href = "/verify.html#verify=1";
            }, 800);
        } catch (error) {
            setStatus(message, "error", "Tidak dapat terhubung ke server. Coba lagi beberapa saat lagi.");
        } finally {
            setButtonLoading(submitButton, false);
        }
    });
}

// ================================
// EMAIL VERIFICATION
// ================================

const verifyForm = document.getElementById("verifyForm");

if (verifyForm) {
    const emailInput = document.getElementById("emailInput");
    const otpInput = document.getElementById("otp");
    const submitButton = verifyForm.querySelector('button[type="submit"]');
    const message = document.getElementById("message");

    const savedEmail = sessionStorage.getItem("verify_email");
    if (savedEmail && emailInput && !emailInput.value) {
        emailInput.value = savedEmail;
        if (otpInput) {
            otpInput.focus();
        }
    }

    if (otpInput) {
        otpInput.addEventListener("input", () => {
            const digitsOnly = otpInput.value.replace(/\D/g, "").slice(0, 6);
            if (otpInput.value !== digitsOnly) {
                otpInput.value = digitsOnly;
            }
            otpInput.removeAttribute("aria-invalid");
        });
    }

    if (emailInput) {
        emailInput.addEventListener("input", () => {
            emailInput.removeAttribute("aria-invalid");
        });
    }

    verifyForm.addEventListener("submit", async (event) => {
        event.preventDefault();

        const email = emailInput.value.trim();
        const otp = otpInput.value.trim();

        if (!/^\d{6}$/.test(otp)) {
            otpInput.setAttribute("aria-invalid", "true");
            otpInput.focus();
            setStatus(message, "error", "Masukkan 6 digit kode OTP berupa angka.");
            return;
        }

        otpInput.removeAttribute("aria-invalid");
        setStatus(message, "loading", "Memverifikasi kode OTP...");
        setButtonLoading(submitButton, true, "Memverifikasi...");

        try {
            const response = await fetch("/api/auth/verify-email", {
                method: "POST",
                headers: {
                    "Content-Type": "application/json"
                },
                body: JSON.stringify({ email, otp })
            });

            const result = await response.json();

            if (!response.ok) {
                setStatus(message, "error", "Verifikasi gagal: " + (result.message || "Kode OTP tidak valid atau sudah kedaluwarsa."));
                return;
            }

            setStatus(message, "success", "Email berhasil diverifikasi. Mengalihkan ke halaman masuk...");
            sessionStorage.setItem("verify_email", email);

            setTimeout(() => {
                window.location.href = "/login.html#verify=1";
            }, 1500);
        } catch (error) {
            setStatus(message, "error", "Tidak dapat terhubung ke server. Coba lagi beberapa saat lagi.");
        } finally {
            setButtonLoading(submitButton, false);
        }
    });
}

const resendButton = document.getElementById("resendOtp");

if (resendButton) {
    resendButton.addEventListener("click", async () => {
        const emailInput = document.getElementById("emailInput");
        const email = emailInput ? emailInput.value.trim() : "";
        const message = document.getElementById("message");

        if (!email) {
            if (emailInput) {
                emailInput.setAttribute("aria-invalid", "true");
                emailInput.focus();
            }
            setStatus(message, "error", "Harap isi alamat email akun Anda sebelum mengirim ulang OTP.");
            return;
        }

        if (emailInput) {
            emailInput.removeAttribute("aria-invalid");
        }

        setStatus(message, "loading", "Mengirim ulang kode OTP...");
        setButtonLoading(resendButton, true, "Mengirim ulang...");

        try {
            const response = await fetch("/api/auth/resend-otp", {
                method: "POST",
                headers: {
                    "Content-Type": "application/json"
                },
                body: JSON.stringify({ email })
            });

            const result = await response.json();

            if (response.ok) {
                setStatus(message, "success", result.message || "OTP baru telah dikirim ke email Anda.");
            } else {
                setStatus(message, "error", result.message || "Gagal mengirim ulang OTP.");
            }
        } catch (error) {
            setStatus(message, "error", "Tidak dapat terhubung ke server. Coba lagi beberapa saat lagi.");
        } finally {
            setButtonLoading(resendButton, false);
        }
    });
}
