#!/usr/bin/env bash
set -euo pipefail

HOOK=".git/hooks/pre-commit"

cat > "$HOOK" << 'HOOK_SCRIPT'
#!/usr/bin/env bash
set -euo pipefail
just ci
HOOK_SCRIPT

chmod +x "$HOOK"
echo "Pre-commit hook installed."
