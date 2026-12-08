# Evidence

Every number in the README comes from a test listed here. Where a number comes from a tool's makers rather than from us, it says so.

## Our tests

| What | Setup | Result |
|---|---|---|
| Lookup vs. a small model on stored facts | Knowledge base of 33 object types, 15 link types, 39 actions; questions frozen before scoring | Lookup: 226 of 229 correct. Small model (Laya, quantized, 449 MB): 33 of 68 held-out questions (48.5%) |
| Small model with the right definition supplied | 161 new questions in four families | No family reached the +19 point improvement bar; largest gain +15 points |
| Laya routing a technical message | One cooling-system alarm message, 4 questions, Ollama 0.40.21, 8 CPU cores under other load | System: correct, 0.69. Equipment failed: correct, 0.91. Open customer question as yes/no: wrong, 0.15. Same as two-option pick: correct, 0.85 |
| Laya speed | Same setup | 4 questions in 3.4 s on CPU, no GPU |
| Docling, PowerPoint | 1 deck | 0.21 s |
| Docling, PDF | 5-page conference paper | 17.5 s; headings and abstract intact |
| Docling, speech | Synthetic voice clip, two sentences | 7.9 s; "coolant distribution unit" heard as "Cool and Distribution Unit" |
| Docling, diagram image | 1 diagram with almost no text | 31.8 s; nearly empty output, as expected |
| Docling memory | PDF layout step | More than 1.8 GB resident |

Tests ran in December 2026 on a Linux server. Laya's answers come from Ollama's server, which is the same program on every system.

| Test | Input | Result |
|---|---|---|
| macOS install without admin | Ollama's `ollama-darwin.tgz`, unpacked in a user folder | Ran and served version 0.40.21; signed with Ollama's Developer ID; still ran with the browser-download mark set |

The Windows and macOS end-to-end runs are still to come.

## Our tests of the `offload` program (0.2.0)

All with Laya in Ollama. These are small samples: they show the tools work, not how accurate they are on your data.

| What | Setup | Result |
|---|---|---|
| `sort`, before the "none of these" option | 5 items against a product taxonomy of 12,378 categories | 3 wrong placements, 40 model calls |
| `sort`, with the "none of these" option at each level (`--abstain` 1.5, the default) | Same 5 items, same taxonomy | 0 wrong placements, 16 model calls. 2 items left unsorted, one of them wrongly (a laptop backpack) |
| `sort --html` with the real viewer page | Same 5 items | The data marker was replaced and the page holds 5 items |
| `find` | One handbook, one question | The right handbook line, in 27 model calls |
| `check` | 5 items, one rule | 3 pass, 1 fail, 1 unsure |
| `census` | 11 files | Kept 6, dropped 5 (3 temporary, 1 empty, 1 duplicate) |
| Viewer | Headless Chrome | 31 of 31 checks passed. Safari and Edge not tested |
| Compactor hooks | Made-up conversations (fixtures) | Every order kept word for word; the summary instructions stayed under the 10,000-character limit. Not tested in a live Enterprise session |


## Makers' figures (not ours)

| Tool | Figure | Source |
|---|---|---|
| Laya | 83.8% accuracy on its own task families; 65.1% on unseen families; calibration error 0.060 | [Laya model page](https://ollama.com/library/laya) |
| Laya | No administrator rights needed for Ollama on Windows | [Ollama Windows docs](https://docs.ollama.com/windows) |

## What these tests do not show

- The lookup test used labels written by the same team that built the knowledge base. It shows the lookup is consistent with the knowledge base, not that the knowledge base is correct.
- The 0.2.0 tests of `sort`, `find` and `check` each used a handful of items. One run of each is not a measurement of accuracy.
- The compactor was tested on made-up conversations, not on a live Team or Enterprise session.
- Safari and Edge were not used to test the viewer.
- One message is a demonstration, not an accuracy measurement. The one-time check in `laya-judge` exists to measure accuracy on your own data.
