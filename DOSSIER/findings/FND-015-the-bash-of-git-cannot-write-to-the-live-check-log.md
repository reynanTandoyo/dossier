<!-- dossier-format: 1 -->
# FND-015 · The bash of Git cannot write to the live-check log of phase 1.1.0

- kind: finding
- status: approved
- created: 2026-12-25T10:13:25+01:00
- author: reyna
- via: reyna - claude
- approved: 2026-12-25T10:13:25+01:00 by reyna
- valid-from: 2026-12-25T10:13:25+01:00
- task: T-713
- topic: release
- code: scripts/live-check.sh
- history: 2026-12-25T10:13:25+01:00 reyna via reyna - claude: created
- history: 2026-12-25T10:13:25+01:00 reyna via reyna - claude: approved

## Observation

On Windows a bash script that phase 1.1.0 starts as the live check cannot write its output: the log file is opened for appending only, and the bash of Git refuses such a file

## Evidence

phase run live-check ended with exit code 1 after 0.3 s without output, the same command passed from PowerShell; a small program that gave bash a file opened with append(true) got a failed echo and an empty file, with write(true) it worked
