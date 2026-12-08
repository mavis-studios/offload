import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DEFAULT_CAP_TOKENS, REPLY_KEEP_CHARS, appendDrawer, applyPlan, buildLayaRequest, collectCalls, custody, decide, drawerPath,
  estimateTokens, findEntry, isUserTyped, joinPath, joinRows, layaStateText, markerText, parseCap, parseLayaAnswers, parsePointer,
  pinnedIndexes, scoreCalls, splitRow,
} from '../hooks/policy.js';
import { callNumber, fakeFs, okResponse, session } from './fixtures.mjs';

test('pins: first message, newest six, every user-typed message; tool results and harness text are not typed', () => {
  const m = session(10, { typedEvery: 3 });
  const pinned = pinnedIndexes(m);
  assert.ok(pinned.has(0));
  for (let i = m.length - 6; i < m.length; i++) assert.ok(pinned.has(i), `newest six include ${i}`);
  m.forEach((x, i) => { if (x.role === 'user' && x.text.startsWith('typed note')) assert.ok(pinned.has(i)); });
  const middle = m.findIndex((x) => x.toolResults && x.toolResults.length);
  assert.ok(!pinned.has(middle + 4) || middle + 4 >= m.length - 6);
  assert.equal(isUserTyped({ role: 'user', text: '<system-reminder>be careful</system-reminder>', toolUses: [] }), false);
  assert.equal(isUserTyped({ role: 'user', text: 'OFFLOAD COMPACT: kept 1 tool results', toolUses: [] }), false);
  assert.equal(isUserTyped({ role: 'user', text: 'Stop hook feedback: x', toolUses: [] }), false);
  assert.equal(isUserTyped({ role: 'user', text: 'hello <system-reminder>r</system-reminder>', toolUses: [] }), true);
  assert.equal(isUserTyped({ role: 'user', text: 'x', toolUses: [], toolResults: [{ tool_use_id: 'a', text: 'y' }] }), false);
});

test('calls under a pin are never judged', () => {
  const m = session(10);
  const calls = collectCalls(m);
  const pinnedCalls = calls.filter((c) => c.pinned).map((c) => c.id);
  // the newest six messages hold calls 7..10 (assistant + result pairs), and call 7's pair straddles the edge
  assert.ok(pinnedCalls.includes('toolu_010'));
  assert.ok(!calls.find((c) => c.id === 'toolu_001').pinned);
});

test('cap math: parseCap, token estimate, default 150,000', () => {
  assert.equal(DEFAULT_CAP_TOKENS, 150000);
  assert.equal(parseCap(undefined), 150000);
  assert.equal(parseCap(''), 150000);
  assert.equal(parseCap('90000'), 90000);
  assert.equal(parseCap('90,000'), 90000);
  assert.equal(parseCap('banana'), 150000);
  assert.equal(parseCap('-5'), 150000);
  assert.equal(estimateTokens('a'.repeat(3500 - 2)), 1000); // JSON adds two quote characters: 3,500 chars is 1,000 tokens
});

test('rules only: oldest tool results move first until the projection is under the cap', () => {
  const m = session(40, { outputChars: 8000 });
  const drawer = '/h/.claude/offload/drawer/s.jsonl';
  const plan = applyPlan(m, new Map(), { session: 's', drawer, cap: 30000, layaState: 'unavailable, rules only' });
  assert.ok(plan.stats.projected_tokens <= 30000, `projected ${plan.stats.projected_tokens}`);
  assert.equal(plan.stats.over_cap, false);
  assert.ok(plan.stats.moved > 0);
  const movedIds = new Set(plan.records.filter((r) => r.kind === 'tool-call').map((r) => r.call_id));
  const ids = [...movedIds].sort();
  // oldest first: the moved set is a prefix of the call order
  assert.deepEqual(ids, Array.from({ length: ids.length }, (_, i) => `toolu_${String(i + 1).padStart(3, '0')}`));
  // the newest calls survive verbatim
  assert.ok(plan.messages.some((x) => (x.toolResults || []).some((r) => r.tool_use_id === 'toolu_040')));
  assert.ok(plan.header.startsWith('OFFLOAD COMPACT: kept '));
});

test('under the cap with no scores: nothing moves', () => {
  const m = session(3, { outputChars: 100 });
  const plan = applyPlan(m, new Map(), { session: 's', drawer: '/d/s.jsonl', cap: 150000, layaState: 'unavailable, rules only' });
  assert.equal(plan.stats.moved, 0);
  assert.equal(plan.stats.kept, 3);
});

test('marker text: tool name, first 120 characters of input, drawer pointer', () => {
  const call = { tool: 'Bash', input: { command: 'q'.repeat(300) }, output: 'o'.repeat(77) };
  const text = markerText(call, '/d/s.jsonl#id=abcdef0123456789');
  assert.match(text, /^\[OFFLOAD moved: tool Bash; input \{"command":"q+; 77 output chars; drawer \/d\/s\.jsonl#id=abcdef0123456789\]$/);
  const inputPart = text.split('; input ')[1].split('; 77 output')[0];
  assert.equal(inputPart.length, 120);
});

test('header first line names kept, moved, the drawer path and the Laya state', () => {
  const m = session(20, { outputChars: 6000 });
  const drawer = 'C:\\Users\\me\\.claude\\offload\\drawer\\s.jsonl';
  const plan = applyPlan(m, new Map(), { session: 's', drawer, cap: 20000, layaState: 'unavailable, rules only' });
  const first = plan.messages[0].text.split('\n')[0];
  assert.match(first, /^OFFLOAD COMPACT: kept \d+ tool results, moved \d+ to the drawer \(C:\\Users\\me\\.claude\\offload\\drawer\\s\.jsonl\); Laya unavailable, rules only$/);
  const used = applyPlan(m, new Map(), { session: 's', drawer, cap: 20000, layaState: 'used' });
  assert.match(used.messages[0].text.split('\n')[0], /; Laya used$/);
});

test('older replies keep 1,500 characters plus a drawer pointer; newest six are untouched', () => {
  const m = session(12, { outputChars: 50 });
  m[1].text = 'R'.repeat(5000); // an old assistant reply
  m[m.length - 3].text = 'S'.repeat(5000); // inside the newest six
  const plan = applyPlan(m, new Map(), { session: 's', drawer: '/d/s.jsonl', cap: 150000, layaState: 'used' });
  const old = plan.messages.find((x) => x.role === 'assistant' && x.text.startsWith('RRRR'));
  assert.ok(old.text.startsWith('R'.repeat(REPLY_KEEP_CHARS)));
  assert.ok(!old.text.startsWith('R'.repeat(REPLY_KEEP_CHARS + 1)));
  assert.match(old.text, /\[OFFLOAD reply capped at 1500 of 5000 chars; drawer \/d\/s\.jsonl#id=[0-9a-f]{16}\]$/);
  const recent = plan.messages.find((x) => x.role === 'assistant' && x.text.startsWith('SSSS'));
  assert.equal(recent.text.length, 5000);
  const record = plan.records.find((r) => r.kind === 'assistant-reply');
  assert.equal(record.message.text.length, 5000); // the full reply is in the drawer record
});

test('user-typed messages survive whole, with their engine handle', () => {
  const m = session(10, { typedEvery: 2 });
  const plan = applyPlan(m, new Map(), { session: 's', drawer: '/d/s.jsonl', cap: 12000, layaState: 'used' });
  for (const n of [2, 4, 6, 8, 10]) assert.ok(plan.messages.some((x) => x.text === `typed note ${n}`));
  assert.ok(plan.messages.some((x) => x.handle === 'h-first'));
});

test('a moved tool call leaves one marker line, and its tool_use and tool_result are both gone', () => {
  const m = session(10, { outputChars: 200 });
  const decisions = new Map([['toolu_002', 'remove']]);
  const plan = applyPlan(m, decisions, { session: 's', drawer: '/d/s.jsonl', cap: 150000, layaState: 'used' });
  const flat = JSON.stringify(plan.messages);
  assert.ok(!flat.includes('"tool_use_id":"toolu_002"'));
  assert.ok(flat.includes('[OFFLOAD moved: tool Read; input {\\"file_path\\":\\"/src/file2.js\\"}'));
  assert.ok(flat.includes('"tool_use_id":"toolu_003"'));
  const rec = plan.records.find((r) => r.call_id === 'toolu_002');
  assert.ok(rec.results[0].text.startsWith('RESULT 2 '));
});

test('pinned calls are never moved even when scored remove', () => {
  const m = session(10, { outputChars: 200 });
  const decisions = new Map([['toolu_010', 'remove'], ['toolu_001', 'remove']]);
  const plan = applyPlan(m, decisions, { session: 's', drawer: '/d/s.jsonl', cap: 150000, layaState: 'used' });
  assert.ok(JSON.stringify(plan.messages).includes('"tool_use_id":"toolu_010"'));
  assert.ok(!JSON.stringify(plan.messages).includes('"tool_use_id":"toolu_001"'));
});

test('Laya request: two-option choice questions with neutral keys a and b, no noul type', () => {
  const calls = collectCalls(session(10)).slice(0, 3);
  const eight = buildLayaRequest('laya', 'x'.repeat(5000), collectCalls(session(20)).slice(0, 8));
  assert.ok(eight.state.request.length <= 160);
  for (const q of Object.values(eight.questions)) {
    assert.ok(JSON.stringify(eight.state).length + JSON.stringify(q).length < 1000, 'one question plus the state stays small enough for a 512 token model');
  }
  const body = buildLayaRequest('laya', 'Fix the login bug', calls);
  assert.equal(body.model, 'laya');
  assert.deepEqual(body.state, { request: 'Fix the login bug' });
  assert.equal(Object.keys(body.questions).length, 3);
  for (const q of Object.values(body.questions)) {
    assert.equal(q.type, 'choice');
    assert.deepEqual(Object.keys(q.criteria), ['a', 'b']);
    assert.match(q.instructions, /^Tool \w+ .* returned \d+ chars: .*\. Keep this tool result for the rest of the session\?$/);
  }
  assert.ok(!JSON.stringify(body).includes('noul'));
});

test('scoring: batches of up to eight, keep at probability 0.5 or more', async () => {
  const calls = collectCalls(session(30)).filter((c) => !c.pinned);
  assert.equal(calls.length, 27); // 30 pairs; pairs 28 to 30 touch the newest six messages and are pinned
  const sizes = [];
  const answer = okResponse((c) => (callNumber(c) % 2 === 0 ? 0.5 : 0.49));
  const post = async (body) => {
    sizes.push(Object.keys(body.questions).length);
    return JSON.parse(answer(body).text);
  };
  const score = await scoreCalls(calls, 'req', post);
  assert.deepEqual(sizes, [8, 8, 8, 3]);
  assert.equal(score.failed, false);
  assert.equal(score.scored, 27);
  const decisions = decide(score.probabilities);
  assert.equal(decisions.get('toolu_002'), 'keep'); // exactly 0.5 keeps
  assert.equal(decisions.get('toolu_001'), 'remove');
  assert.equal(layaStateText(score, 27), 'used');
});

test('scoring failure: first failed batch stops asking; state says unavailable, rules only', async () => {
  const calls = collectCalls(session(30)).filter((c) => !c.pinned);
  let asked = 0;
  const score = await scoreCalls(calls, 'req', async () => { asked += 1; throw new Error('timeout'); });
  assert.equal(asked, 1);
  assert.equal(score.failed, true);
  assert.equal(score.scored, 0);
  assert.equal(layaStateText(score, calls.length), 'unavailable, rules only');
});

test('scoring: a malformed answer counts as unavailable', async () => {
  const calls = collectCalls(session(12)).filter((c) => !c.pinned);
  const score = await scoreCalls(calls, 'req', async () => ({ answers: { k0: { choice: 'a' } } }));
  assert.equal(score.failed, true);
  assert.throws(() => parseLayaAnswers({ answers: { k0: { probabilities: { a: 1.2 } } } }, calls.slice(0, 1)));
});

test('scoring: a spent budget stops asking and reports partial use', async () => {
  const calls = collectCalls(session(30)).filter((c) => !c.pinned);
  let t = 0;
  const score = await scoreCalls(calls, 'req', async (b) => JSON.parse(okResponse(() => 0.9)(b).text), { budgetMs: 100, now: () => (t += 60) });
  assert.equal(score.failed, true);
  assert.ok(score.scored > 0 && score.scored < calls.length);
  assert.match(layaStateText(score, calls.length), /^used for \d+ of 27 tool results, rules only for the rest$/);
});

test('drawer: path joins on Windows and Unix, pointers round trip', () => {
  assert.equal(joinPath('C:\\Users\\me', '.claude', 'offload'), 'C:\\Users\\me\\.claude\\offload');
  assert.equal(joinPath('/Users/me/', '.claude'), '/Users/me/.claude');
  assert.equal(drawerPath('C:\\Users\\me', 'abc-1'), 'C:\\Users\\me\\.claude\\offload\\drawer\\abc-1.jsonl');
  assert.equal(drawerPath('/home/me', '../evil'), '/home/me/.claude/offload/drawer/.._evil.jsonl');
  assert.deepEqual(parsePointer('/h/d/s.jsonl#id=0123456789abcdef'), { path: '/h/d/s.jsonl', id: '0123456789abcdef' });
  assert.equal(parsePointer('/h/d/s.jsonl'), null);
});

test('drawer: appends rows, rotates before a segment passes its size, splits oversized rows', async () => {
  const fs = fakeFs();
  const rows = Array.from({ length: 6 }, (_, i) => ({ id: `0000000000000${i}aa`, ts: 't', session: 's', kind: 'tool-call', payload: 'z'.repeat(400) }));
  const out = await appendDrawer(fs, '/d/s.jsonl', rows, { segmentBytes: 1200, stamp: () => 111 });
  assert.equal(out.written, 6);
  assert.ok(out.rotated >= 1);
  const names = [...fs.files.keys()];
  assert.ok(names.some((n) => /\/d\/s\.111\.\d+\.jsonl$/.test(n)));
  const all = [...fs.files.values()].join('');
  assert.equal(all.split('\n').filter(Boolean).length, 6);
  // a second call appends to the hot file
  await appendDrawer(fs, '/d/s.jsonl', [{ id: 'ffffffffffffffff', ts: 't', session: 's', kind: 'k', payload: 'p' }], { segmentBytes: 1e6 });
  assert.ok(fs.files.get('/d/s.jsonl').includes('ffffffffffffffff'));
  // a row over the row limit is split into parts that join back whole
  const big = { id: 'abababababababab', ts: 't', session: 's', kind: 'tool-call', results: [{ text: 'B'.repeat(5000) }] };
  const parts = splitRow(big, 1500);
  assert.ok(parts.length > 1);
  assert.ok(parts.every((p) => p.length <= 1500));
  const back = joinRows(parts.map((p) => JSON.parse(p)));
  assert.equal(back.results[0].text.length, 5000);
  assert.equal(findEntry([parts.join('\n')], 'abababababababab').results[0].text.length, 5000);
});

test('custody: typed messages only, newest first within the budget', () => {
  const m = session(6, { typedEvery: 2 });
  const kept = custody(m, 60);
  assert.ok(kept.every((x) => x.role === 'user' && isUserTyped(x)));
  assert.equal(kept[kept.length - 1].text, 'Now run the tests and tell me what fails.');
  assert.ok(kept.reduce((s, x) => s + x.text.length, 0) <= 60);
});
