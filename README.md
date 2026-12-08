<p align="center"><img src="assets/mavis-studios-mark.svg" width="96" alt="Mavis Studios logo"></p>

# Offload

**Let your AI assistant think. Let your laptop do the routine work.**

Offload is a small set of add-ons (called *skills*) for [Claude Code](https://docs.claude.com/en/docs/claude-code/overview). They move three kinds of everyday work off the paid AI model and onto free tools that run on your own computer:

- **Looking things up** in a knowledge base you already trust
- **Sorting and flagging** lots of items by a rule you set
- **Turning messy files** (PDFs, slides, spreadsheets, scans, recordings) into clean text

The assistant still does the thinking. It just stops spending your money reading whole documents to find one fact, or reading a hundred emails one by one to sort them.

Everything installs into your own user folder. **No administrator rights are needed**, so it works on a locked-down work laptop.

> **Status: alpha (v0.1.1).** Each part has been tested on its own (see [docs/evidence.md](docs/evidence.md)). Full end-to-end runs on Windows and macOS have not been done yet. Reports are welcome.

---

## Why this exists

Large AI models are billed by the amount of text they read and write. A lot of that text is spent on jobs that don't need a large model at all:

| The job | What usually happens | What Offload does instead |
|---|---|---|
| "What is part X connected to?" | The model reads several documents to find the answer | A plain lookup in your knowledge base returns the answer directly |
| "Sort these 200 tickets by urgency" | The model reads all 200 | A small local decision model sorts them; the AI model reviews only the unclear ones |
| "Read this folder of files" | The model reads raw PDFs and slides | A local converter turns them into short text first |

In our tests, a plain lookup answered **226 of 229** factual questions correctly. A small AI model asked to find the same facts by "walking" the knowledge base got **48.5%** right. For questions about stored facts, no model is the best model.

## What's inside

| Skill | What it does | Runs on |
|---|---|---|
| [`kit-check`](skills/kit-check/SKILL.md) | Checks your computer once and reports which parts work | Your computer |
| [`graph-ask`](skills/graph-ask/SKILL.md) | Answers factual questions from your knowledge base by lookup | Plain text search, no model |
| [`laya-judge`](skills/laya-judge/SKILL.md) | Sorts, routes, flags and rates items by a rule you define | [Laya](https://ollama.com/library/laya), a small decision model, in [Ollama](https://ollama.com) |
| [`ingest-dump`](skills/ingest-dump/SKILL.md) | Converts a folder of mixed files into text | [Docling](https://github.com/docling-project/docling) |

## How it works

```mermaid
flowchart LR
    Q[Your question or task] --> C[Claude Code]
    C -->|fact lookup| G[graph-ask<br/>plain search]
    C -->|sort, flag, rate| L[laya-judge<br/>local model]
    C -->|messy files| D[ingest-dump<br/>Docling]
    G --> C
    L -->|confident answers| C
    L -->|unsure items| C
    D --> C
    C --> A[Answer]
```

Claude Code decides which tool fits, reads the short result, and handles anything the tools can't: explanations, judgment calls and writing.

`laya-judge` never runs unchecked on a new kind of task. The first time, the assistant labels 30 to 50 examples itself, measures where the local model agrees with it, and only trusts the local model above that confidence. That one-time cost is the only AI spend; every later run is free. Details: [docs/how-it-works.md](docs/how-it-works.md).

## Quickstart

**You need:** Claude Code on Windows or macOS, and [Ollama](https://ollama.com/download) 0.40.4 or newer. Both install without admin rights; see [docs/install.md](docs/install.md).

1. **Download** this repository: **Code → Download ZIP**, or the latest [release](../../releases).
2. **Copy** each folder inside `skills/` into your personal skills folder:
   - Windows: `%USERPROFILE%\.claude\skills\`
   - macOS and Linux: `~/.claude/skills/`
3. **Ask Claude Code:** `run kit-check`

`kit-check` downloads the local model, tests each part and tells you what's ready. To convert files you also need [uv](https://github.com/astral-sh/uv/releases); see [docs/install.md](docs/install.md) for the no-admin steps.

## Using it

Ask Claude Code in plain words. For example:

- "Use graph-ask: which systems connect to cooling loop 2?"
- "Use laya-judge to sort the emails in this folder by department and urgency."
- "Use ingest-dump on the folder `C:\Users\me\Downloads\site-visit`."

`graph-ask` needs your knowledge base in [`graph/`](graph/README.md) as two simple files, one for things and one for the links between them.

## Limits

- `laya-judge` reads **English text only**, about 512 words per item.
- It is a decision model. It picks from options you give it and never writes text.
- Its makers report 83.8% accuracy on tasks it was trained for and **65.1% on new kinds of tasks**. That gap is why the one-time check above is mandatory.
- Speech transcription can mishear technical terms. In our test it heard "Cool and Distribution Unit" for "coolant distribution unit".
- Pictures with little or no text produce little or no output.
- Converting a PDF needs about 2 GB of free memory.

## Roadmap

- **0.2.0:** image and audio understanding with [EmbeddingGemma 2](https://ollama.com/library/embeddinggemma-2), for "find similar" and sorting photos and recordings
- A sample knowledge base, so `graph-ask` works out of the box
- Recorded end-to-end runs on Windows and macOS

## Contributing

Bug reports, test results from your own machine, and new skills are welcome. See [CONTRIBUTING](https://github.com/mavis-studios/.github/blob/main/CONTRIBUTING.md).

## License

[Apache License 2.0](LICENSE). The tools Offload uses have their own licenses: Laya (Apache-2.0), Docling (MIT), Ollama (MIT), uv (Apache-2.0 or MIT).

## Credits

Offload stands on [Ollama](https://ollama.com), [Laya](https://ollama.com/library/laya) by Convai Innovations, [Docling](https://github.com/docling-project/docling) by IBM Research and the LF AI & Data Foundation, and [uv](https://github.com/astral-sh/uv) by Astral.

---

*Offload is **KIT-001** from [Mavis Studios](https://github.com/mavis-studios): open tools that keep routine work local.*
