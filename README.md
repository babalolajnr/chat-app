# Chat App

A minimal real-time chat application built with **Laravel for Rust**, **Inertia v3**, **Svelte 5**, **Tailwind CSS**, and **Reverb** WebSockets.

## Features

- **Real-Time Chat & Presence**: Live message delivery (`MessageSent`, `MessageDeleted`), room online member lists via Reverb presence channels (`presence-rooms.{room}`), and typing indicators via client `whisper` events.
- **Public & Private Rooms**: Room creation, message counts, and authorization via `RoomPolicy` and `MessagePolicy` (`#[policy]`).
- **Full Authentication Suite**:
  - Session login, registration, and logout with rate limiting (`Throttle`).
  - Email verification (`MustVerifyEmail`, `RequireVerifiedEmail`, signed verification links).
  - Password reset flow (`Passwords<User>`, throttled forgot/reset endpoints).
  - Account settings (`/settings/profile`) for profile updates, password changes, logging out other browser sessions, and account deletion.
  - Stateless bearer API token guard (`RequestGuard` with SHA-256 hashed tokens) protecting `/api/me` and `/api/rooms`.
- **Redis Cache & Queues**: Broadcasts, queued event listeners (`#[listener(queued)]`), and room stats caching (`CACHE_STORE=redis`, `QUEUE_CONNECTION=redis`).
- **MailDev Integration**: Custom `MaildevTransport` (`MAIL_MAILER=maildev`) capturing verification, password reset, and `@mention` emails locally.
- **Console & Scheduling**: `chat:stats` CLI command and scheduled hourly stats refresh.

## Prerequisites

- Rust (edition 2024 / toolchain 1.99+)
- Node.js 22+
- Docker & Docker Compose

## Quick Start

1. **Configure environment** (optional if using defaults in `.env.example`):

   ```bash
   cp .env.example .env
   ```

2. **Start backing services** (PostgreSQL 18, Redis 7, MailDev):

   ```bash
   docker compose up -d --wait
   ```

3. **Run database migrations and seed demo data**:

   ```bash
   cargo run -- migrate
   cargo run -- db:seed
   ```

4. **Install frontend dependencies and start all dev processes** (HTTP server, queue worker, Reverb WebSocket server, and Vite):

   ```bash
   npm install
   npm run dev
   ```

## Local URLs & Demo Accounts

- **Application**: `http://localhost:8000`
- **MailDev Web UI**: `http://localhost:1080`
- **Demo Users** (pre-verified):
  - `alice@example.com` / `password`
  - `bob@example.com` / `password`

## Useful Commands

```bash
# Backend
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run -- chat:stats

# Frontend
npm run types:check
npm run check
npm run build
```
