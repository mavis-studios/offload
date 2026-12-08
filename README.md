<p align="center"><img src="assets/mavis-studios-mark.svg" width="96" alt="Mavis Studios logo"></p>

# Offload

**Let your AI assistant think. Let your laptop do the routine work.**

**Version 0.2.1** (2026-12-08) · [Download](https://github.com/mavis-studios/offload/releases/latest) · [What changed](CHANGELOG.md) · [For IT reviewers](docs/for-it.md)

Offload is a small set of add-ons (called *skills*) for [Claude Code](https://docs.claude.com/en/docs/claude-code/overview). They move three kinds of everyday work off the paid AI model and onto free tools that run on your own computer:

- **Looking things up** in a knowledge base you already trust
- **Sorting and flagging** lots of items by a rule you set
- **Turning messy files** (PDFs, slides, spreadsheets, scans, recordings) into clean text

The assistant still does the thinking. It just stops spending your money reading whole documents to find one fact, or reading a hundred emails one by one to sort them.

Version 0.2.0 adds three more parts: a small program called `offload` that lists, sorts, searches and checks in one step, a web page for browsing sorted results, and a helper that keeps your own instructions when Claude Code shortens a long conversation.

Everything installs into your own user folder. **No administrator rights are needed**, so it works on a locked-down work laptop.

> **Status: alpha (v0.2.1).** Each part has been tested on its own, on small samples (see [docs/evidence.md](docs/evidence.md)). Full end-to-end runs on Windows and macOS have not been done yet. Reports are welcome.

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

New in 0.2.0:

| Part | What it does | Runs on |
|---|---|---|
| [The `offload` program](cli/README.md) | Lists and cleans a folder (`census`), sorts items into a category tree (`sort`), finds the passage that answers a question (`find`), and checks items against a rule (`check`) | Your computer. `sort`, `find` and `check` use Laya in Ollama; `census` uses no model |
| [The viewer](viewer/README.md) | Shows sorted results, or any table, as columns you click through | Your web browser, one file, no internet needed |
| [The compactor](plugin/README.md) | When Claude Code shortens a long conversation, keeps every instruction you typed word for word | Claude Code, by one of two routes (see the compactor's page) |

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

**To add the program** (optional, and no admin rights needed):

1. On the latest [release](../../releases) page, download the zip for your system:
   - Windows: `offload-x86_64-pc-windows-msvc.zip`
   - Mac with an Apple chip (M1 or newer): `offload-aarch64-apple-darwin.zip`
   - Mac with an Intel chip: `offload-x86_64-apple-darwin.zip`
   - Linux: `offload-x86_64-unknown-linux-gnu.zip`
2. Unzip it into a new folder named `offload` in your home folder. The zip holds one file, the program.
3. Open a terminal and run it once to see that it starts: `~/offload/offload version` (on Windows: `%USERPROFILE%\offload\offload.exe version`).

On a Mac, the first start may be stopped with a message about an unverified developer. [docs/install.md](docs/install.md) shows how to clear that on your own files. It also shows how to add the folder to your PATH, which the compactor needs.

## Using it

Ask Claude Code in plain words. For example:

- "Use graph-ask: which systems connect to cooling loop 2?"
- "Use laya-judge to sort the emails in this folder by department and urgency."
- "Use ingest-dump on the folder `C:\Users\me\Downloads\site-visit`."

`graph-ask` needs your knowledge base in [`graph/`](graph/README.md) as two simple files, one for things and one for the links between them.

### The program, one example each

Start Ollama first (`sort`, `find` and `check` ask the local model; `census` does not). Each command prints a short summary for you and the full result as JSON. Items files are plain text with one JSON object per line, such as `{"id": 1, "name": "Hiking backpack"}`.

- **Census:** list a folder and drop the clutter (temporary files, empty files, duplicates). Dropped files are saved in a second file with the reason.
  `offload census Downloads --out census.jsonl`
- **Sort:** place each item in a category tree, and write a page you can browse.
  `offload sort --items products.jsonl --tree categories.txt --field name --html view.html`
- **Find:** keep only the passage of a long text that answers a question.
  `offload find --text handbook.md --question "How many days of notice do I give before leave?"`
- **Check:** mark each item pass, fail or unsure against a rule in plain words.
  `offload check --items tickets.jsonl --field name --rule "mentions equipment failure"`
- **Viewer:** open `view.html` (the page `sort --html` wrote) by double-clicking it. To look at other data, double-click [`viewer/columns.html`](viewer/columns.html) and drop a `.json` or `.jsonl` file on it, for example `census.jsonl`. The file is read in your browser and goes nowhere.

The compactor is covered in [plugin/README.md](plugin/README.md). `offload kit-check` tells you which of its two routes your account can use.

## Limits

- `laya-judge` reads **English text only**, about 512 words per item.
- It is a decision model. It picks from options you give it and never writes text.
- Its makers report 83.8% accuracy on tasks it was trained for and **65.1% on new kinds of tasks**. That gap is why the one-time check above is mandatory.
- Speech transcription can mishear technical terms. In our test it heard "Cool and Distribution Unit" for "coolant distribution unit".
- Pictures with little or no text produce little or no output.
- Converting a PDF needs about 2 GB of free memory.
- `sort` would rather leave an item unsorted than put it in the wrong place. In our test it misfiled nothing, but it also left two of five items unsorted, and one of those (a laptop backpack) had a right answer. The setting `--abstain` trades one against the other: higher sorts more items, lower makes fewer mistakes. Check the Unsorted pile yourself.
- The `sort`, `find` and `check` tests used small samples (5 items, one handbook, 5 items). They show the tools work. They do not measure how accurate they are on your data.
- The compactor keeps your orders word for word in our tests, but those tests used made-up conversations. It has **not been tried in a live Enterprise session**. On Team and Enterprise sign-ins, the mod route does not run unless an administrator installs it for the organization; the settings-hooks route does, unless an administrator has set `allowManagedHooksOnly`.
- The viewer passed its checks in headless Chrome only. Safari and Edge are untested.

## Roadmap

- **0.3.0:** image and audio understanding with [EmbeddingGemma 2](https://ollama.com/library/embeddinggemma-2), for "find similar" and sorting photos and recordings
- A sample knowledge base, so `graph-ask` works out of the box
- Recorded end-to-end runs on Windows and macOS
- Trying the compactor in a live Enterprise session
- Viewer checks in Safari and Edge

## Contributing

Bug reports, test results from your own machine, and new skills are welcome. See [CONTRIBUTING](https://github.com/mavis-studios/.github/blob/main/CONTRIBUTING.md).

## License

[Apache License 2.0](LICENSE). The tools Offload uses have their own licenses: Laya (Apache-2.0), Docling (MIT), Ollama (MIT), uv (Apache-2.0 or MIT), RDM (MIT).

## Credits

Offload stands on [Ollama](https://ollama.com), [Laya](https://ollama.com/library/laya) by Convai Innovations, [Docling](https://github.com/docling-project/docling) by IBM Research and the LF AI & Data Foundation, [uv](https://github.com/astral-sh/uv) by Astral, and [RDM](https://github.com/rawwerks/rdm) by rawwerks, the decision-model library behind the `offload` program.

---

*Offload is **KIT-001** from [Mavis Studios](https://github.com/mavis-studios): open tools that keep routine work local.*
