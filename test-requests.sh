#!/usr/bin/env bash
set -euo pipefail
source ./test-lib.sh

make_user test-a
make_user test-b
login test-a >/dev/null
login test-b >/dev/null

# answer <user> <id> <accept|reject>
answer() { code -b "$JARS/$1" -X POST "$BASE/requests/$2/$3"; }

echo "[1] Answering from the page"
yes=$(book test-a "Accept me")
no=$(book test-a "Reject me")
check "accept" 303 "$(answer test-a "$yes" accept)"
check "accepted" approved "$(status test-a "$yes")"
check "reject" 303 "$(answer test-a "$no" reject)"
check "rejected" denied "$(status test-a "$no")"

echo "[2] Answering twice"
check "goes back to the list" 303 "$(answer test-a "$yes" reject)"
check "keeps the first answer" approved "$(status test-a "$yes")"

echo "[3] Someone else's booking"
other=$(book test-b "Caller for B")
check "not found" 404 "$(answer test-a "$other" accept)"
check "is unchanged" pending "$(status test-b "$other")"

echo "[4] A name with HTML in it"
book test-a "<b>Bold</b>" >/dev/null
page=$(curl -s -b "$JARS/test-a" "$BASE/requests")
check "is escaped" no "$([[ "$page" == *"<b>Bold"* ]] && echo yes || echo no)"
check "is on the page" yes "$([[ "$page" == *"Bold"* ]] && echo yes || echo no)"

finish
