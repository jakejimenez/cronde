#!/bin/bash
# Cronde PostToolUse hook for CronCreate
# Install by adding to ~/.claude/settings.json:
# {
#   "hooks": {
#     "PostToolUse": [{
#       "matcher": "CronCreate",
#       "hooks": [{ "type": "command", "command": "cronde import-hook" }]
#     }]
#   }
# }

# Pipe stdin to cronde import-hook
exec cronde import-hook
