# How Offload works

Offload splits work by what kind of thinking it needs.

| Kind of work | Example | Best tool | Why |
|---|---|---|---|
| **Recall** a stored fact | "Which pump feeds loop 2?" | A lookup (`graph-ask`) | The answer already exists. Searching for it is exact and free. |
| **Judge** an item against a rule | "Is this email about billing?" | A small decision model (`laya-judge`) | The rule is fixed and the items are many. A small model answers in milliseconds to seconds. |
| **Convert** a file into text | A scanned PDF | A converter (`ingest-dump`) | Reading file formats is a solved problem. It needs no AI model to reason. |
| **Reason** about something new | "Why did this keep failing?" | The large AI model | This is what it is for. |

The first three are routine. Offload sends them to local tools, so the large model's budget goes to the fourth.

## Lookup: `graph-ask`

Your knowledge base is stored as two text files in [`graph/`](../graph/README.md): one line per thing (a pump, a site, a document) and one line per link between things. The assistant turns your question into a search, finds the matching lines, and answers from them. It cites the line it used, and says "not in the knowledge base" when nothing matches.

We tested this against a small AI model that tried to find the same facts by walking the knowledge base itself. The plain lookup was right 226 times out of 229; the model was right 48.5% of the time. Even when we handed the model the correct definition, it did not reach our accuracy bar.

## Judgment: `laya-judge`

[Laya](https://ollama.com/library/laya) is a decision model. You give it a piece of text and up to 64 questions. Each question is one of three kinds:

- **Pick one** from a list (route this email to billing, technical or sales)
- **Yes or no** (did equipment fail?)
- **Place on a scale** (urgency 0, 1 or 2)

It returns a probability for each option. It cannot write text, so it cannot invent facts.

### The one-time check

Laya was trained on general tasks. On a new kind of task its makers measured 65.1% accuracy, so Offload never trusts it blindly:

1. The large AI model labels 30 to 50 real examples of the new task.
2. Laya answers the same examples.
3. Offload finds the confidence level above which Laya agrees with those labels at least 95% of the time.
4. From then on, Laya's answers above that level are used directly. Anything below goes to the large model.
5. The rule and its threshold are saved, so the check runs once per kind of task.

### Ask yes/no questions as "pick one"

In our tests, asking "Is there an open customer question?" as a yes/no question gave 0.15 (wrong). Asking the same thing as a pick-one with two fully worded options gave 0.85 (right). `laya-judge` always asks yes/no questions as a two-option pick.

## The `offload` program

The same split, in one program. `census` lists a folder and drops clutter without any model. `sort` walks each item down a category tree one level at a time, asks Laya at every level, and checks the final placement once more. At every level Laya also has a "none of these" option; if it wins, the item stays at the parent or goes to Unsorted. `find` halves a long text again and again and keeps the smallest passage that answers the question. `check` asks one yes/no question per item and reports pass, fail or unsure. Laya only chooses between options, so none of these commands can write text or invent a fact.

## Conversion: `ingest-dump`

[Docling](https://github.com/docling-project/docling) reads PDFs (including scans), Word, PowerPoint, Excel, images, email files, audio and video, and writes Markdown and JSON. The assistant then searches the converted text instead of opening raw files.

Speech is transcribed with Whisper. It can mishear technical terms, so treat transcripts of jargon-heavy recordings as drafts.
