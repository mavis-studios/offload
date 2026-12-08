---
name: ingest-dump
description: Convert a messy folder of files (PDF, Word, PowerPoint, Excel, images, Outlook mail, audio, video) into Markdown and JSON locally with Docling, so the assistant reads short text instead of raw files. Use when the user hands over a file dump.
---

# ingest-dump

Do not read the raw files into context. Convert them first, then read only what the question needs.

1. Check `.claude/offload-status.txt` in the home folder. If missing, run kit-check first. If it says `ingest off`, say why in one line and stop.
2. Run:
   `uvx --from "docling[asr]" docling convert "<dump folder>" --to md --to json --output "<dump folder>/_converted" --image-export-mode placeholder`
   Audio and video need ffmpeg on PATH. Old `.doc`, `.xls`, `.ppt` need LibreOffice: tell the user to Save As the modern format instead.
3. List what converted and what failed (file name and the error line). Do not retry a failed file more than once.
4. Answer from `_converted/*.md` with Grep first; open a whole file only when Grep cannot answer.
5. If a knowledge base exists in `graph/`, offer to add one node per converted file: id, title, path, type, date.
