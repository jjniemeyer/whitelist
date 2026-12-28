DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM bookings) THEN
        RAISE EXCEPTION
            'Bookings need an owner. Reset with: docker compose down -v';
    END IF;
END $$;

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE CHECK (email = LOWER(email)),
    password_hash TEXT NOT NULL,
    slug VARCHAR(50) NOT NULL UNIQUE
        CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE bookings
    ADD COLUMN user_id UUID NOT NULL REFERENCES users(id);

DROP INDEX idx_bookings_status;
CREATE INDEX idx_bookings_user
    ON bookings(user_id, status, created_at DESC);
