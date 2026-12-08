---
name: graph-ask
description: Answer factual questions about your systems, projects and terms by looking them up in the knowledge base in graph/, instead of reading documents. Use first for "what is", "which", "where", "who owns" and "what connects to" questions.
---

# graph-ask

The knowledge base is the source of the answer. Your job is to turn the question into a lookup. In testing, a plain lookup answered 226 of 229 factual questions correctly; a small model walking the same knowledge base answered 48.5%.

1. Turn the question into one or more lookups: a name, a type, or a link (from, to, kind).
2. Search `graph/nodes.jsonl` and `graph/edges.jsonl` with Grep. Search case-insensitively. Try full names first, then aliases, word stems and synonyms. Read only the matching lines.
3. Answer from those lines and cite each node `id` you used. If nothing matches, say "not in the knowledge base" before using any other source.
4. "Why" and "what if" questions are not lookups. Answer them yourself, using the matching lines as the facts.
5. Do not open source documents when a knowledge-base line already answers the question.
