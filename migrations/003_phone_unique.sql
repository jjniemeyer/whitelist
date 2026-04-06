-- Verify no duplicates exist before adding constraint
DO $$
BEGIN
    IF EXISTS (
        SELECT phone_number, COUNT(*)
        FROM whitelist_entries
        GROUP BY phone_number
        HAVING COUNT(*) > 1
    ) THEN
        RAISE EXCEPTION 'Duplicate phone numbers exist. Clean up before adding UNIQUE constraint.';
    END IF;
END $$;

-- Add UNIQUE constraint
ALTER TABLE whitelist_entries
    ADD CONSTRAINT whitelist_entries_phone_number_unique UNIQUE (phone_number);
