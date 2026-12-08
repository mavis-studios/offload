---
name: laya-judge
description: "Fast local decisions with the Laya model in Ollama, at no AI-model cost. Use to sort, route, flag or rate many items (emails, files, RFP lines, alarms, tickets) by a stated rule. It picks one of a list, answers true or false, or places an item on a rubric, with calibrated probabilities."
---

# laya-judge

Laya is a 421M decision model (Apache-2.0) served by Ollama at `http://localhost:11434/v1/systemone`. It generates no text. It scores the options you define and returns probabilities. It needs Ollama 0.40.4 or newer and `ollama pull laya` once.

## When to use it, and when not

- Use it for many short items judged by one rule. One call can ask up to 64 questions about the same text.
- Do not use it for arithmetic, counting, dates or multi-hop graph lookups. Use code or graph-ask for those.
- English text only. Each question has a 512-token budget, so send a short `state`: the subject, a summary, or the first part of the document.

## How to call it

1. Write the request to a temp file `req.json`:
   `{"model":"laya","state":"<text or JSON object>","questions":{"<name>":{"type":"choice|noul|score","instructions":"<question>","criteria":<see below>}}}`
   - `choice`: criteria is an object, option name to description (2 to 26 options, keep it under about 20). Add a `none` option if nothing may fit.
   - Yes or no: use a two-option `choice` with neutral keys `a` and `b`, each described in full words. Do not use `noul` by default: on 2026-12-07 it answered 0.15 to "Does the message contain an open question from the customer?" for a message that did; the same question as a two-option choice answered 0.85 yes.
   - `score`: criteria is an array of level descriptions, lowest first.
2. Run `curl -s http://localhost:11434/v1/systemone -H "Content-Type: application/json" -d "@req.json"`. On Windows, type `curl.exe` instead of `curl`.
3. Read `answers.<name>`: `choice` plus `probabilities` and `confidence`, or `noul` (probability of true), or `score`.

## The gate (do not skip)

Laya's probabilities are calibrated on its makers' data, not on yours. Before trusting a rule on a batch:

1. You (Claude) label 30 to 50 items of that batch by hand once. That is the only token spend.
2. Run Laya on the same items. Find the confidence where Laya matches your labels at 95% or better.
3. From then on, accept Laya's answer at or above that confidence. Send items below it to Claude.
4. Record the rule, the threshold and the match rate in `laya-rules.md` beside this file, so the next run skips steps 1 to 3.

If `noul` answers stay on "no", ask the same question as a two-option `choice` with neutral keys.
