# Project wiki: how it works

This folder is the project's memory between sessions, kept by the agents that work on NERORUN
(pattern: Karpathy's LLM Wiki; skill `llm-wiki`). People read it; agents write it.

- **Sources** (never edited from here): the code, `docs/adr/`, `docs/architecture.md`, the guides,
  `GLOSSARY.md`, research notes, commits.
- **Pages** (here): short syntheses that link to their sources. One topic per page.
- `index.md`: every page with one line. Read it first.
- `log.md`: append-only, newest last. Entry heading: `## [YYYY-MM-DD] <kind> | <title>`, kind one of
  `ingest`, `decision`, `lesson`, `lint`, `query`.

Maintenance:

- After a piece of work lands, update the pages it touches and append a log entry.
- When a page and the code disagree, the code wins: fix the page and log a `lint` entry.
- Use the glossary's terms. No secrets, hostnames or personal data.
