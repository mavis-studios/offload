# Your knowledge base

`graph-ask` reads two files in this folder. Both are [JSON Lines](https://jsonlines.org): one JSON object per line.

## `nodes.jsonl`: the things

```json
{"id": "cdu-2", "type": "equipment", "name": "CDU-2", "aliases": ["coolant distribution unit 2"], "properties": {"site": "site-a", "capacity_kw": 1200}}
{"id": "loop-2", "type": "system", "name": "Secondary cooling loop 2", "aliases": ["loop 2"], "properties": {"fluid": "PG-25"}}
```

## `edges.jsonl`: the links

```json
{"from": "cdu-2", "to": "loop-2", "kind": "feeds"}
```

Any tool that exports a knowledge graph, a spreadsheet of assets or a database can produce these two files. Keep names and aliases in the words people actually use, because the lookup searches for them.
