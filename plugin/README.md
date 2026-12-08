# offload-compact

A Claude Code *mod* (a plugin that runs code inside Claude Code) that replaces the built-in compaction summary. It keeps what you typed, scores old tool results with the small local model Laya (in Ollama), and moves what it removes to a drawer file you can read back. No Python, no administrator rights.

## Two routes: pick the one your account can use

This folder holds both ways to keep your orders through a compaction. Each answers "which account am I on?"

**Route A: settings hooks.** Works on any account, including Team and Enterprise, unless an administrator has set `allowManagedHooksOnly`. It uses the `offload` program ([cli/](../cli/README.md)) and two small settings files in this folder. It keeps every order you typed word for word and keeps the instructions for the summary under the 10,000-character limit Claude Code sets on this hook. It does not score or move tool results; that is Route B's job.

- Install the program first ([docs/install.md](../docs/install.md), step 4).
- Merge `settings-hooks.json` into `~/.claude/settings.json`. On Windows, merge `settings-hooks.windows.json` instead, which calls `offload.exe`. Merge means: copy the `PreCompact` and `SessionStart` entries into the `hooks` section of that file, keeping what is already there. No administrator rights are needed.
- Run `offload kit-check`. It reads the managed settings it is allowed to read and says whether `allowManagedHooksOnly` is set. If it is, your hooks will not run, and an administrator has to install these two hooks.

**Route B: the mod** (the rest of this page). Use it on a personal or API account, or when an administrator installs it as an organization plugin. On a Team or Enterprise sign-in, Claude Code's built-in guard skips a mod you install yourself, so its compaction hook does not run there. See "Requirements and the admin check" below.

Both routes were tested on made-up conversations only. Neither has been tried in a live Enterprise session.

## What it does

When Claude Code compacts a conversation (the `/compact` command, or automatically near the limit), this mod rebuilds the conversation instead of summarizing it:

- **Always kept word for word:** the first message, the newest 6 messages, and every message you typed (not tool results, not harness reminders).
- **Older assistant replies** keep their first 1,500 characters plus a drawer pointer.
- **Older tool calls:** Laya is asked, in batches of up to 8, "keep this tool result for the rest of the session?", with your latest request as the state. A result stays when the keep probability is 0.5 or more. The rest move to the drawer and leave one line: tool name, first 120 characters of the input, and a drawer pointer.
- **No answer from Ollama within 5 seconds:** rules only. The oldest tool results move to the drawer first until the projected size is under the cap.
- **Cap:** projected size under 150,000 tokens (characters / 3.5, an estimate, not a tokenizer count). Change it with the environment variable `OFFLOAD_COMPACT_CAP`. The cap pass runs after Laya too, so the size limit holds even when Laya keeps everything.
- **Never silent.** The first line of the compacted context always says what happened:
  `OFFLOAD COMPACT: kept N tool results, moved M to the drawer (<path>); Laya used` or `... Laya unavailable, rules only`.
  If only part of the batches were scored, it reads `Laya used for K of N tool results, rules only for the rest`.
- **Drawer:** every removed item is written in full to `~/.claude/offload/drawer/<session>.jsonl` (on Windows, `%USERPROFILE%\.claude\offload\drawer\<session>.jsonl`) before it is removed. One JSON object per line, with an `id`. A file near 3 MiB is rotated to `<session>.<stamp>.<n>.jsonl`; a very large entry is split into parts that share an id.
- **If the drawer cannot be written**, nothing is removed: the compaction is skipped, the original conversation is kept, and a notice says why.
- **If the mod itself fails or times out**, the built-in summary runs, but the first line says `OFFLOAD COMPACT: FELL BACK to the built-in summary (reason)` and every message you typed is repeated after it.

## Read a moved item back

Each marker ends in a pointer: `.../<session>.jsonl#id=<hex>`.

- `/offload-recall <pointer> [offset]` prints that entry into the session (60,000 characters per page; the reply says how to get the next page).
- Or ask Claude to read the drawer file with its Read tool and find the line whose `id` matches.

## Requirements and the admin check (read this first)

- **Claude Code v2.1.321 or later; Team and Enterprise v2.1.326 or later.** Check: `claude --version`.
- **Mods must be allowed.** An administrator blocks installed mods with the managed setting `allowManagedModsOnly` (and blocks everything with `disableAllHooks`).
- **Enterprise and Team sign-in loads a built-in guard, and the guard passes over `session.compact` hooks in mods you install yourself.** On such an account this mod's compaction hook does not run, and Claude Code compacts with its built-in summary. The `/plugin` screen says so in a note such as `Its hooks on session.compact do not run here`. The fix is the administrator's: install the mod as one of the organization's mods (`enabledPlugins`, `extraKnownMarketplaces` and `prependPlugins` in managed settings). Docs: https://code.claude.com/docs/en/plugins/mods/admin.md
- Ollama running locally with the `laya` model, default endpoint `http://127.0.0.1:11434/v1/systemone`. Without it, the mod still works in rules-only mode.
- The mod's network call goes through Claude Code's `$.http.fetch`. An organization web-fetch policy can refuse it; the result is rules-only mode, announced on the first line.

How to check on your machine, in a shell:

```
claude --version
claude plugin validate ./offload-compact        # lists the hooks and calls the mod makes
claude --plugin-dir ./offload-compact --debug   # then look for "refused by cc-plugin-sec-default" or "allowManagedModsOnly"
```

In a session, run `/plugin`: a dim line under the tabs names the mods that loaded (`1 mod active · offload-compact`). Then open the plugin's details and look for the "do not run here" note.

## Install (no administrator rights)

Load for one session: `claude --plugin-dir /path/to/offload-compact`.
To keep it, add a marketplace that lists the plugin and run `/plugin install offload-compact@<marketplace>`. After installing from a shell while a session is open, run `/reload-plugins`.

## Settings (environment variables)

| Variable | Default | Meaning |
|---|---|---|
| `OFFLOAD_COMPACT_CAP` | 150000 | Projected size cap in tokens |
| `OFFLOAD_COMPACT_OVERHEAD` | 0 | Tokens to add for the system prompt and tools, which the mod cannot see |
| `OFFLOAD_LAYA_URL` | `http://127.0.0.1:11434/v1/systemone` | Laya endpoint |
| `OFFLOAD_LAYA_TIMEOUT_MS` | 5000 | Per-request wait before rules-only mode |
| `OFFLOAD_LAYA_BUDGET_S` | 60 | Total time for scoring in one compaction |

## Known limits

- **Laya's context is 512 tokens**, and each question is read together with the whole state. The request (160 characters) is the state; each question carries its own call in one line (input 70 characters, output head 60). Longer text would be refused by Ollama with a 400.
- **Speed:** a batch of 8 took 6 to 11 seconds on the CPU test machine, longer than the 5 second wait. Set `OFFLOAD_LAYA_TIMEOUT_MS` higher if your laptop is slower than 5 seconds per batch, or accept rules-only mode.
- **Laya's answers were nearly flat in our probe** (keep probabilities 0.63 to 0.97 for relevant and unrelated results alike, and different with the keys swapped). Treat the scoring as a weak signal; the cap and the drawer are the safety net.
- Hidden reasoning blocks of old assistant turns are not visible to a mod. Old messages are rebuilt from their visible text, so those blocks are dropped without a drawer copy.
- Token counts are estimates (characters / 3.5).

## Tests

```
cd offload-compact
node --test tests/*.test.mjs        # unit tests, plain Node 20 or later
claude plugin validate .            # static check of the hooks module
claude plugin test                  # runs tests/compact.test.ts in the real hook engine
```

## Credits

See `NOTICE`. Algorithm and function-hook pattern informed by tamaratran/fast-jev-compaction (MIT); drawer custody informed by cth9191/jev-compaction-plus.
