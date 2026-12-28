#!/usr/bin/env bash
set -euo pipefail
source ./test-lib.sh

make_user test-a
make_user test-b

echo "[1] Logging in"
check "right password" 303 "$(login test-a)"
check "second user" 303 "$(login test-b)"
wrong=$(curl -s "$BASE/login" -d 'email=test-a@example.com&password=wrong')
unknown=$(curl -s "$BASE/login" -d 'email=nobody@example.com&password=wrong')
check "wrong password" 401 \
  "$(code "$BASE/login" -d 'email=test-a@example.com&password=wrong')"
check "same page for an unknown email" "$wrong" "$unknown"

echo "[2] Every private route without a login"
public=" /health /style.css /login "
none="00000000-0000-0000-0000-000000000000"
paths=$(grep -oP '"\K/[^"]*(?=")' src/main.rs | sort -u)
for path in $paths; do
  [[ "$public" == *" $path "* ]] && continue
  url="$BASE${path//\{id\}/$none}"
  closed=no
  for method in GET POST PATCH; do
    result=$(code -X "$method" "$url")
    case "$result" in
      401 | 303) closed=yes ;;
      405) ;; # No such method on this route.
      *) closed="$method gave $result"; break ;;
    esac
  done
  check "$path is closed" yes "$closed"
done
check "a page leads to the login" "$BASE/login" \
  "$(curl -s -o /dev/null -w '%{redirect_url}' "$BASE/requests")"

echo "[3] A form from another website"
check "refused" 403 \
  "$(code -X POST -H 'Sec-Fetch-Site: cross-site' "$BASE/login")"

echo "[4] Someone else's booking"
id=$(book test-b "Caller for B")
check "can't be read" 404 "$(code -b "$JARS/test-a" "$BASE/api/bookings/$id")"
check "can't be answered" 404 \
  "$(code -b "$JARS/test-a" -X PATCH "$BASE/api/bookings/$id" \
    -H 'Content-Type: application/json' -d '{"status":"approved"}')"
check "is unchanged" pending "$(status test-b "$id")"
check "isn't in the list" 0 \
  "$(curl -s -b "$JARS/test-a" "$BASE/api/bookings" |
    jq --arg id "$id" '[.data[] | select(.id == $id)] | length')"

echo "[5] Only pages with a login touch the session"
cookies() {
  curl -s -o /dev/null -D - -b "$JARS/test-a" "$BASE$1" |
    grep -ci '^set-cookie' || true
}
check "/requests renews it" 1 "$(cookies /requests)"
check "/style.css doesn't" 0 "$(cookies /style.css)"
check "/health doesn't" 0 "$(cookies /health)"

echo "[6] Logging out"
check "works before" 200 "$(code -b "$JARS/test-a" "$BASE/api/bookings")"
check "leads to the login" 303 \
  "$(code -b "$JARS/test-a" -X POST "$BASE/logout")"
check "the old cookie is dead" 401 \
  "$(code -b "$JARS/test-a" "$BASE/api/bookings")"

finish
