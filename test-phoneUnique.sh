#!/usr/bin/env bash
set -euo pipefail

BASE="http://localhost:4040/api/whitelist"
PASS=0
FAIL=0

check() {
    local label="$1" expected="$2" actual="$3"
    if [ "$actual" -eq "$expected" ]; then
        echo "PASS: $label (HTTP $actual)"
        PASS=$((PASS + 1))
    else
        echo "FAIL: $label (expected $expected, got $actual)"
        FAIL=$((FAIL + 1))
    fi
}

cleanup() {
    local ids
    ids=$(curl -s "$BASE" | jq -r '.data.data[]? | select(.name == "Test User" or .name == "Different User") | .id')
    for id in $ids; do
        curl -s -o /dev/null -X DELETE "$BASE/$id"
        echo "  Deleted $id"
    done
}

echo "=== Phone Number Uniqueness Tests ==="
echo
echo "Pre-test cleanup..."
cleanup
echo

# 1. Create entry
status=$(curl -s -o /dev/null -w '%{http_code}' -X POST "$BASE" \
    -H "Content-Type: application/json" \
    -d '{"phone_number": "555-234-5678", "name": "Test User"}')
check "Create entry" 200 "$status"

# 2. Duplicate (different format, same number after normalization)
status=$(curl -s -o /dev/null -w '%{http_code}' -X POST "$BASE" \
    -H "Content-Type: application/json" \
    -d '{"phone_number": "(555) 234-5678", "name": "Duplicate"}')
check "Reject duplicate" 409 "$status"

# 3. Different number works
status=$(curl -s -o /dev/null -w '%{http_code}' -X POST "$BASE" \
    -H "Content-Type: application/json" \
    -d '{"phone_number": "555-234-9999", "name": "Different User"}')
check "Different number" 200 "$status"

echo
echo "Post-test cleanup..."
cleanup

echo
echo "=== Results: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ] || exit 1
