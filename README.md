# Whitelist

A booking app built with Rust, Axum, and PostgreSQL. Callers ask for a phone call; you log in and accept or reject.

## Requirements

- Rust (stable)
- Docker & Docker Compose (for PostgreSQL)
- `jq` (for the test scripts)

## Setup

```bash
# Start PostgreSQL
docker compose up -d

# Configure environment
cp .env.example .env

# Create an account: name, email, slug (migrations run automatically)
cargo run -- create-user "Jo" jo@example.com jo

# Run the server
cargo run
```

`INSECURE_COOKIES=1` in `.env` is for local work only. Without it, the login cookie needs HTTPS.

`create-user` asks for the password twice, or reads it from standard input in a script. The password needs at least 12 characters. The slug can have lowercase letters, digits, and single hyphens between them.

Log in at `http://localhost:4040/login`. There is no password reset yet: locally, reset the database with `docker compose down -v`, which deletes all its data.

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| GET | `/style.css` | Stylesheet |
| GET | `/login` | Login page |
| POST | `/login` | Log in |
| POST | `/logout` | Log out |
| GET | `/requests` | Your requests |
| POST | `/requests/{id}/accept` | Accept a request |
| POST | `/requests/{id}/reject` | Reject a request |
| GET | `/api/bookings` | List bookings (optional `?status=` filter) |
| POST | `/api/bookings` | Create a booking |
| GET | `/api/bookings/{id}` | Get booking |
| PATCH | `/api/bookings/{id}` | Approve or deny booking |

`/api/bookings` needs a login and gives a `401` without one. The requests pages and `/logout` lead to `/login` instead. You only see your own bookings.

## Usage Examples

Log in, and save the cookie:
```bash
curl -c cookies.txt localhost:4040/login \
  --data-urlencode 'email=jo@example.com' \
  --data-urlencode 'password=<your password>'
```

Create a booking:
```bash
curl -b cookies.txt -X POST localhost:4040/api/bookings \
  -H 'Content-Type: application/json' \
  -d '{"caller_name":"Jane Doe","caller_phone":"555-234-5678","caller_email":"jane@example.com","call_reason":"Schedule repair"}'
```

Approve a booking:
```bash
curl -b cookies.txt -X PATCH localhost:4040/api/bookings/<id> \
  -H 'Content-Type: application/json' \
  -d '{"status":"approved"}'
```

Deny a booking:
```bash
curl -b cookies.txt -X PATCH localhost:4040/api/bookings/<id> \
  -H 'Content-Type: application/json' \
  -d '{"status":"denied"}'
```

List pending bookings:
```bash
curl -b cookies.txt 'localhost:4040/api/bookings?status=pending'
```

## Testing

With the server running, and `INSECURE_COOKIES=1` in `.env`:

```bash
./test.sh           # Booking API: lifecycle, validation, and errors
./test-login.sh     # Login, logout, and access to private routes
./test-requests.sh  # Accepting and rejecting from the page
```

The scripts create two accounts, `test-a` and `test-b`, and leave their bookings in the database.

## Development

```bash
cargo check    # Type-check
cargo clippy   # Lint
cargo fmt      # Format
cargo test     # Unit tests
```
