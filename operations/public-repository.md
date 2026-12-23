# What stays out of a public repository

This repository is public. Anything committed to it, in a file, a commit message or a pull request, is readable by anyone and
may be cached or indexed after it is deleted. Operations guides are where a private identifier is most likely to slip in, so
this page says what may be written and what may not, and how the rule is checked. The rule is in
[spec/07](../spec/07-non-functional-requirements.md) (NFR-5, "A public repository holds no private identifiers"), and the
task is RE-30.

## What may and may not appear

| Here, in the repository | Private only, never in the repository |
| --- | --- |
| The order of the steps, and which are done by hand | Cloud project IDs and numbers; organisation, folder and billing-account IDs; Workspace customer IDs; cost codes |
| The APIs and roles a design needs | Service addresses, `run.app` and custom domains alike, before launch |
| How a control is shaped and how to check that it works | OAuth client IDs and secrets, tokens, keys |
| Commands written with placeholders (`<project-id>`, `<region>`) | Email addresses of people: who reaches an environment, who approves a release, who an alert goes to |
| Which controls are enforced | Which are not, or carry an exception; rate-limit, firewall and cost thresholds |
| Reserved example names (`example.com`, `*.example`, `*.test`, `*.invalid`) and `noreply@` addresses | Break-glass and recovery steps, and raw audit or command output from a private environment |

The maintainer's published contact address (security policy, licence, code owners, crate metadata) is public on purpose and
is the one personal address that appears.

## Where the private values live

Outside the repository: a private state store or secret manager that the deployment reads, or the operator's own private
record (who approves, who holds a break-glass account). This repository names the place and the shape, never the value.

## How the rule is checked

- **Before each commit**, search the changed files, the commit message and the pull request body for the patterns below, and
  move every match that is not a placeholder to the private store:

  ```sh
  git diff --cached -U0 | grep -nEi -e '\.run\.app' -e '(organizations|folders|billingAccounts)/[0-9A-Za-z-]{6,}' \
    -e 'GOCSPX-' -e '[0-9]{8,}-[a-z0-9]{20,}\.apps\.googleusercontent\.com' -e '\b[0-9A-F]{6}-[0-9A-F]{6}-[0-9A-F]{6}\b' \
    -e '[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}' | grep -viE 'example\.|\.test|\.invalid|noreply'
  ```

- **A scan enforces it for files:** `python3 scripts/check-public-identifiers.py` reads every tracked text file, runs in
  `scripts/pre-push.sh` and in CI's `secrets` job, and `--self-test` plants one of each pattern, and one in a file whose name is not
  ASCII, and shows them found. A finding
  is fixed by moving the value out, or, once it has been read and judged harmless (a made-up address in a test), listed with a
  reason in [`governance/public-identifiers-allow.txt`](../governance/public-identifiers-allow.txt). An entry that matches
  nothing is an error.
- **What the scan skips:** itself and the allow-list, which have to quote the identifiers they look for (and its self-test plants
  one of each), and pictures, fonts, archives and other files that are not text, by their suffix. Each run says how many files it
  read and how many of each kind it did not. Any other file that is not UTF-8 text fails the scan, and a file's name is read too. Until 2026-12-23 it passed over every file whose name is
  not ASCII (2,500, all translations) without a word (AU-153); they were then read, and held nothing.
- **What the scan cannot see:** a commit message or a pull request body. The search above, before the commit, is the person's.
- **What it does not replace:** gitleaks (CI's `secrets` job, and `scripts/pre-push.sh` where it is installed) finds credentials; this finds
  identifiers.

## Tested and not tested

The scan was run over the tracked files on 2 December 2026 and found only the allow-listed entries; its self-test and a
planted identifier in a staged file both failed it as intended. The patterns come from DHCW's runbook for a Google Cloud
project; they were not checked against any other cloud's identifiers (AWS account numbers and Azure subscription GUIDs are
not looked for).
