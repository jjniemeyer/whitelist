BASE="http://localhost:4040"
PASSWORD="correct horse battery"
JARS=$(mktemp -d)
trap 'rm -rf "$JARS"' EXIT
PASS=0
FAIL=0

# check <description> <expected> <actual>
check() {
  if [[ "$2" == "$3" ]]; then
    echo "  PASS: $1"
    PASS=$((PASS + 1))
  else
    echo "  FAIL: $1 (expected '$2', got '$3')"
    FAIL=$((FAIL + 1))
  fi
}

# code <curl arguments>: prints only the status code
code() { curl -s -o /dev/null -w '%{http_code}' "$@"; }

# Does nothing if the user is there from an earlier run.
make_user() {
  echo "$PASSWORD" |
    cargo run -q -- create-user "$1" "$1@example.com" "$1" \
      >/dev/null 2>&1 || true
}

# login <user>: saves the cookie in $JARS/<user>
login() {
  code -c "$JARS/$1" "$BASE/login" \
    --data-urlencode "email=$1@example.com" \
    --data-urlencode "password=$PASSWORD"
}

# book <user> <caller name>: prints the new booking's id
book() {
  jq -n --arg name "$2" '{caller_name: $name, caller_phone: "555-234-5678"}' |
    curl -s -b "$JARS/$1" "$BASE/api/bookings" \
      -H 'Content-Type: application/json' -d @- |
    jq -r '.data.id'
}

# status <user> <id>
status() {
  curl -s -b "$JARS/$1" "$BASE/api/bookings/$2" | jq -r '.data.status'
}

finish() {
  echo "=== Results: $PASS passed, $FAIL failed ==="
  [[ "$FAIL" -eq 0 ]]
}
