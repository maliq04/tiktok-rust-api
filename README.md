# tiktok-rust-api

A Rust web API and dashboard built with Axum and MySQL (`sqlx`) for downloading TikTok videos, managing user accounts, and tracking API key usage.

## Features

- **Video Download API**: `/api/download` powered by `rahad-all-downloader`
- **Authentication**: User registration, email OTP verification, and JWT login (`/api/auth/*`)
- **User Dashboard**: Overview stats, API key management, request history, and profile/security settings (`/api/user/*`)
- **Static Frontend**: Served from `public/`

## Tech Stack

- **Framework**: Axum 0.8 + Tokio
- **Database**: MySQL via `sqlx` 0.8
- **Auth & Security**: `argon2`, `jsonwebtoken`, `sha2`
- **Email**: `lettre` (SMTP)

## Getting Started

### Prerequisites

- Rust (Edition 2021)
- MySQL database

### Setup

1. Clone the repository:
   ```bash
   git clone https://github.com/maliq04/tiktok-rust-api.git
   cd tiktok-rust-api
   ```

2. Configure environment variables in a `.env` file (database URL, JWT secret, SMTP settings, etc.).

3. Run database migrations (see `migrations/001_dashboard_tables.sql`).

4. Start the server:
   ```bash
   cargo run
   ```

## API Endpoints

- `GET /api/health` — Health check
- `GET /api/download` — Download video
- `POST /api/auth/register` — Register a new user
- `POST /api/auth/verify-email` — Verify email with OTP
- `POST /api/auth/resend-otp` — Resend verification OTP
- `POST /api/auth/login` — Login and receive JWT
- `GET /api/user/overview` — Dashboard overview
- `GET /api/user/api-keys` — List API keys
- `POST /api/user/api-keys` — Create an API key
- `PATCH /api/user/api-keys/{id}` — Update an API key
- `DELETE /api/user/api-keys/{id}` — Delete an API key
- `GET /api/user/request-history` — View request history
- `PATCH /api/user/profile/username` — Update username
- `POST /api/user/security/change-password` — Change password
