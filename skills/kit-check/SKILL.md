---
name: kit-check
description: First-run check for Offload. Tests Ollama, the laya model, uv and Docling on this computer, and records which parts (lookup, judgment, ingest) work. Run before the other Offload skills on a new computer.
---

# kit-check

Run each step yourself. Do not ask the user to run anything. Record every result; one failure does not stop the others. On Windows use `curl.exe`; on macOS and Linux use `curl`.

1. **Ollama.** Run `ollama --version`. It passes at 0.40.4 or newer. On macOS, if `ollama` is not found and `~/ollama/ollama` exists, add `~/ollama` to PATH for this shell and retry. If `curl -s http://localhost:11434/api/version` gets no answer, start the server in the background with `ollama serve` and retry. If Ollama is older or missing, tell the user in one line to follow step 1 of docs/install.md.
2. **Laya.** Run `ollama list`. If `laya` is missing, run `ollama pull laya`. Then write this to `req.json`:
   `{"model":"laya","state":"Pump B tripped on low flow.","questions":{"t":{"type":"choice","instructions":"Did equipment fail?","criteria":{"a":"Yes, equipment failed or tripped.","b":"No equipment failed."}}}}`
   and run `curl -s http://localhost:11434/v1/systemone -H "Content-Type: application/json" -d "@req.json"`. It passes when `answers.t.choice` is `a`.
3. **uv.** Run `uv --version`. If it is not found, add the folder from docs/install.md to PATH for this shell and retry: `%USERPROFILE%\bin` on Windows, `~/.local/bin` on macOS and Linux.
   On macOS, a program downloaded through a browser can be stopped with "cannot be opened because the developer cannot be verified". For uv, uvx and ffmpeg that the user put in their own folder, clear that mark with `xattr -d com.apple.quarantine <file>` and retry. This needs no administrator rights. Do not do this for anything outside the user's own folders.
4. **Docling.** Pick the smallest PDF in the user's Downloads folder. Run `uvx docling convert "<that PDF>" --to md --output "<temp folder>/kit-check"`. It passes when a `.md` file appears.
5. Write `.claude/offload-status.txt` in the user's home folder. Write one line per part: `lookup ok`, `judgment ok` or `judgment off <reason>`, and `ingest ok` or `ingest off <reason>`. Add the date.
   A message such as "blocked by your administrator" or "This app can't run" means company policy blocked the program. Record it as `off policy`, and do not try to get around it.
6. Tell the user which parts are ready, in one sentence.
