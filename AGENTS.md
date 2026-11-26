# definitive-ux

Agent Skills repository. Every skill lives in `skills/<name>/SKILL.md` (frontmatter `name` + `description`, body with the rules) and optional `references/` and `agents/openai.yaml`.

Working on this repo:

- Edit the skill body, never only the README. The description is the trigger; keep it specific and a little pushy.
- Framework API facts go only in `skills/stack-map/SKILL.md`; web and mobile idioms in `skills/stack-map/maps/web.md`.
- New use cases: add a router row in `skills/definitive-ux/SKILL.md` and a playbook in `skills/definitive-ux/references/playbooks.md`.
- Evals in `evals/<case>/` follow the `claude plugin eval` layout; add a Rust fixture when a rule is Rust-specific.
- ASCII punctuation only in every file: no middle dot, em or en dash, typed arrows, ellipsis character, curly quotes, multiplication or comparison signs, emoji. Name a character by code point when a rule must mention it. Check with the `rg` command in `skills/definitive-ux/references/slop-tells.md` (character tells) before committing; accented letters in Spanish trigger phrases are fine.
- Commits: single-line Conventional Commit.
