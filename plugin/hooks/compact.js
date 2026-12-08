/** Offload compact: replaces Claude Code's built-in compaction summary with a policy that keeps your words,
 *  scores old tool results with a small local model (Laya in Ollama), and moves what it removes to a drawer file.
 *  The policy lives in policy.js; this file is the thin host layer (session id, files, the network call).
 *
 *  Algorithm and function-hook pattern informed by tamaratran/fast-jev-compaction (MIT). See NOTICE. */
import {
  CUSTODY_BUDGET_CHARS,
  LAYA_BUDGET_MS,
  LAYA_TIMEOUT_MS,
  appendDrawer,
  applyPlan,
  custody,
  decide,
  drawerPath,
  fallbackHeader,
  findEntry,
  joinPath,
  latestRequest,
  layaStateText,
  collectCalls,
  parseCap,
  parseNumber,
  parsePointer,
  pinnedIndexes,
  safeSessionName,
  scoreCalls,
} from './policy.js';

const DEFAULT_LAYA_URL = 'http://127.0.0.1:11434/v1/systemone';
const RECALL_PAGE_CHARS = 60000;

async function homeFolder($) {
  return (await $.env.get('HOME')) || (await $.env.get('USERPROFILE')) || '.';
}

/** File access for the drawer, over the host's file calls. */
function drawerIo($) {
  return {
    exists: (p) => $.fs.exists(p),
    size: async (p) => (await $.fs.stat(p)).size,
    read: (p) => $.fs.read(p),
    write: (p, text) => $.fs.write(p, text),
    rename: (from, to) => $.fs.rename(from, to),
  };
}

/** One request to the local model; rejects on a network error, a bad status, or no answer within the timeout. */
function layaPost($, url, timeoutMs) {
  return async (body) => {
    const res = await $.http.fetch(url, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
      timeoutMs,
    });
    if (!res.ok) throw new Error(`Laya answered status ${res.status}`);
    return JSON.parse(res.text);
  };
}

async function compactSession($, event) {
  const mainSession = await $.session.id();
  const session = safeSessionName(event.agentId ? `${mainSession}-agent-${event.agentId}` : mainSession);
  const home = await homeFolder($);
  const drawer = drawerPath(home, session);
  const messages = Array.isArray(event.messages) ? event.messages : [];
  const cap = parseCap(await $.env.get('OFFLOAD_COMPACT_CAP'));
  const overhead = parseNumber(await $.env.get('OFFLOAD_COMPACT_OVERHEAD'), 0);
  const url = (await $.env.get('OFFLOAD_LAYA_URL')) || DEFAULT_LAYA_URL;
  const timeoutMs = parseNumber(await $.env.get('OFFLOAD_LAYA_TIMEOUT_MS'), LAYA_TIMEOUT_MS) || LAYA_TIMEOUT_MS;
  const budgetMs = parseNumber(await $.env.get('OFFLOAD_LAYA_BUDGET_S'), LAYA_BUDGET_MS / 1000) * 1000;

  // 1. Ask the local model about the old tool results no pin protects.
  const pinned = pinnedIndexes(messages);
  const judged = collectCalls(messages, pinned).filter((c) => !c.pinned);
  let score = null;
  let decisions = new Map();
  if (judged.length) {
    score = await scoreCalls(judged, latestRequest(messages), layaPost($, url, timeoutMs), { budgetMs });
    decisions = decide(score.probabilities);
  }

  // 2. Build the new conversation and the drawer rows. Nothing is removed yet.
  const plan = applyPlan(messages, decisions, { session, drawer, cap, overhead, layaState: layaStateText(score, judged.length) });

  // 3. Every removed item reaches the drawer before the new conversation is returned.
  if (plan.records.length) {
    try {
      await appendDrawer(drawerIo($), drawer, plan.records);
    } catch (err) {
      const failure = new Error(String((err && err.message) || err));
      failure.drawer = true;
      throw failure;
    }
  }
  return plan;
}

/** The built-in summary, announced on the first line, with every typed message repeated after it. */
async function builtInWithCustody($, event, next, reason) {
  const header = fallbackHeader(reason);
  $.ui.log(header);
  $.ui.toast(header, { timeoutMs: 15000 });
  const native = await next(event);
  if (native.skip) return native;
  const orders = custody(event.messages, CUSTODY_BUDGET_CHARS);
  return { ...native, messages: [{ role: 'user', text: header, toolUses: [] }, ...orders, ...native.messages] };
}

async function compactHook($, event, next) {
  // A precompute run installs nothing and would write the drawer for nothing.
  if (event.trigger === 'precompute') return { skip: 'offload-compact does not precompute' };
  let plan = null;
  try {
    plan = await compactSession($, event);
  } catch (err) {
    const reason = String((err && err.message) || err || 'unknown').slice(0, 200);
    if (err && err.drawer) {
      // Nothing was removed and nothing is lost: keep the conversation as it is and say why.
      const text = `OFFLOAD COMPACT skipped: the drawer could not be written (${reason}); the original conversation is kept.`;
      $.ui.log(text);
      $.ui.toast(text, { timeoutMs: 15000 });
      return { skip: text };
    }
    // Any other failure: never a silent built-in summary.
    return builtInWithCustody($, event, next, reason);
  }
  $.ui.log(plan.header);
  $.ui.toast(plan.header, { timeoutMs: 15000 });
  return { messages: plan.messages };
}

/** The hook threw or ran out of time. Claude Code would skip it and run its own summary without a word; say so instead. */
async function compactFailed($, event, next) {
  if (next.called) return next(event);
  if (event.trigger === 'precompute') return { skip: 'offload-compact does not precompute' };
  return builtInWithCustody($, event, next, `the compactor failed: ${next.error && next.error.kind ? next.error.kind : 'unknown'}`);
}

export function register(on) {
  on('session.compact', compactHook).catch(compactFailed);

  on('session.start', async ($, event, next) => {
    // Registered last and guarded: a refused name must not stop the session from starting.
    try {
      await $.command.register({
        name: 'offload-recall',
        description: 'Print an item the compactor moved to the drawer',
        argumentHint: '<pointer> [offset]',
      });
    } catch (_) {
      /* the command is optional; the drawer file can be read directly */
    }
    return next(event);
  });

  on('command.run', { command: 'offload-recall' }, async ($, event) => {
    const parts = String(event.args ?? '').trim().split(/\s+/);
    const pointer = parsePointer(parts[0]);
    const offset = Math.max(0, Number(parts[1]) || 0);
    if (!pointer) {
      return { text: 'Usage: /offload-recall <pointer> [offset]. The pointer is the path ending in #id=<hex> from a moved-item line.' };
    }
    const base = pointer.path.replace(/\.jsonl$/, '');
    const texts = [];
    if (await $.fs.exists(pointer.path)) texts.push(await $.fs.read(pointer.path));
    const dir = pointer.path.replace(/[\\/][^\\/]*$/, '');
    const name = base.slice(dir.length + 1);
    let listing = [];
    try {
      listing = await $.fs.list(dir);
    } catch (_) {
      listing = [];
    }
    for (const entry of listing) {
      if (entry.kind === 'file' && entry.name.startsWith(name + '.') && entry.name.endsWith('.jsonl')) {
        texts.push(await $.fs.read(joinPath(dir, entry.name)));
      }
    }
    const found = findEntry(texts, pointer.id);
    if (!found) return { text: `No drawer entry ${pointer.id} in ${pointer.path} or its older segments.` };
    const full = JSON.stringify(found, null, 2);
    const page = full.slice(offset, offset + RECALL_PAGE_CHARS);
    const more = full.length > offset + RECALL_PAGE_CHARS ? `\n[more: /offload-recall ${parts[0]} ${offset + RECALL_PAGE_CHARS}]` : '';
    return { text: page + more };
  });
}
