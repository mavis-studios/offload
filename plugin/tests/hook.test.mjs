import test from 'node:test';
import assert from 'node:assert/strict';
import { callNumber, fakeFs, fakeHost, loadHandlers, okResponse, session } from './fixtures.mjs';

const DRAWER = '/home/me/.claude/offload/drawer/sess-1.jsonl';
const env = { HOME: '/home/me', OFFLOAD_COMPACT_CAP: '30000' };

test('write before remove: the drawer file is written before the new conversation is returned', async () => {
  const handlers = await loadHandlers();
  const fs = fakeFs();
  const { $, calls } = fakeHost({ env, fs, post: okResponse(() => 0.1) });
  const result = await handlers['session.compact']($, { trigger: 'auto', messages: session(30, { outputChars: 6000 }) }, async () => { throw new Error('native must not run'); });
  assert.ok(result.messages, 'a compacted conversation comes back');
  const drawer = fs.files.get(DRAWER);
  assert.ok(drawer, 'drawer file exists');
  // every moved call is in the drawer in full
  const rows = drawer.split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const moved = rows.filter((r) => r.kind === 'tool-call');
  assert.ok(moved.length >= 20);
  assert.ok(moved.every((r) => r.results[0].text.length > 6000));
  // and the markers in the result point at those rows
  const markers = result.messages.filter((m) => m.text.startsWith('[OFFLOAD moved:')).flatMap((m) => m.text.split('\n'));
  assert.equal(markers.length, moved.length);
  for (const line of markers) assert.ok(rows.some((r) => line.includes(`#id=${r.id}]`)));
  // ordering: the write call is logged by the host before the handler resolved
  assert.ok(calls.ui.findIndex((c) => c[0] === 'fs.write') >= 0);
  assert.match(result.messages[0].text.split('\n')[0], /^OFFLOAD COMPACT: kept \d+ tool results, moved \d+ to the drawer \(\/home\/me\/\.claude\/offload\/drawer\/sess-1\.jsonl\); Laya used$/);
});

test('a drawer that cannot be written keeps the whole conversation and says so', async () => {
  const handlers = await loadHandlers();
  const { $, calls } = fakeHost({ env, post: okResponse(() => 0.1), failWrite: true });
  const result = await handlers['session.compact']($, { trigger: 'auto', messages: session(30, { outputChars: 6000 }) }, async () => { throw new Error('native must not run'); });
  assert.equal(result.messages, undefined);
  assert.match(result.skip, /^OFFLOAD COMPACT skipped: the drawer could not be written \(EACCES/);
  assert.ok(calls.ui.some((c) => c[0] === 'toast'));
});

test('no answer from Laya: rules only, oldest first, and the first line says so', async () => {
  const handlers = await loadHandlers();
  const fs = fakeFs();
  const { $, calls } = fakeHost({ env, fs }); // no post: the fetch rejects
  const result = await handlers['session.compact']($, { trigger: 'auto', messages: session(30, { outputChars: 6000 }) }, async () => { throw new Error('native must not run'); });
  assert.equal(calls.fetch.length, 1, 'one request, then no more asking');
  assert.equal(calls.fetch[0][1].timeoutMs, 5000);
  assert.equal(calls.fetch[0][0], 'http://127.0.0.1:11434/v1/systemone');
  assert.match(result.messages[0].text.split('\n')[0], /; Laya unavailable, rules only$/);
  const rows = fs.files.get(DRAWER).split('\n').filter(Boolean).map((l) => JSON.parse(l)).filter((r) => r.kind === 'tool-call');
  const ids = rows.map((r) => r.call_id).sort();
  assert.deepEqual(ids, Array.from({ length: ids.length }, (_, i) => `toolu_${String(i + 1).padStart(3, '0')}`));
});

test('a non-200 answer counts as unavailable', async () => {
  const handlers = await loadHandlers();
  const { $ } = fakeHost({ env, post: () => ({ ok: false, status: 500, text: 'err' }) });
  const result = await handlers['session.compact']($, { trigger: 'manual', messages: session(30, { outputChars: 6000 }) }, async () => { throw new Error('no'); });
  assert.match(result.messages[0].text.split('\n')[0], /Laya unavailable, rules only$/);
});

test('Laya keeps what it scores at 0.5 or more and the cap still holds', async () => {
  const handlers = await loadHandlers();
  const fs = fakeFs();
  const { $, calls } = fakeHost({ env: { HOME: '/home/me' }, fs, post: okResponse((c) => (callNumber(c) % 2 ? 0.8 : 0.2)) });
  const result = await handlers['session.compact']($, { trigger: 'auto', messages: session(30, { outputChars: 500 }) }, async () => { throw new Error('no'); });
  assert.equal(calls.fetch.length, 4); // 27 judged calls: 8 + 8 + 8 + 3
  const text = JSON.stringify(result.messages);
  assert.ok(text.includes('"tool_use_id":"toolu_001"')); // odd ids kept
  assert.ok(!text.includes('"tool_use_id":"toolu_002"')); // even ids moved
  assert.match(result.messages[0].text.split('\n')[0], /; Laya used$/);
});

test('the cap comes from OFFLOAD_COMPACT_CAP and the default is 150,000', async () => {
  const handlers = await loadHandlers();
  const run = async (e) => {
    const { $ } = fakeHost({ env: e });
    const r = await handlers['session.compact']($, { trigger: 'auto', messages: session(60, { outputChars: 20000 }) }, async () => { throw new Error('no'); });
    return r.messages[0].text;
  };
  assert.match(await run({ HOME: '/h', OFFLOAD_COMPACT_CAP: '50000' }), /to fit the 50000 token cap/);
  assert.match(await run({ HOME: '/h' }), /to fit the 150000 token cap/);
});

test('Windows: the drawer path uses the profile folder and backslashes', async () => {
  const handlers = await loadHandlers();
  const fs = fakeFs();
  const { $ } = fakeHost({ env: { USERPROFILE: 'C:\\Users\\me', OFFLOAD_COMPACT_CAP: '30000' }, fs });
  const result = await handlers['session.compact']($, { trigger: 'auto', messages: session(30, { outputChars: 6000 }) }, async () => { throw new Error('no'); });
  assert.ok(fs.files.has('C:\\Users\\me\\.claude\\offload\\drawer\\sess-1.jsonl'));
  assert.match(result.messages[0].text, /\(C:\\Users\\me\\\.claude\\offload\\drawer\\sess-1\.jsonl\)/);
});

test('precompute installs nothing and writes nothing', async () => {
  const handlers = await loadHandlers();
  const fs = fakeFs();
  const { $ } = fakeHost({ env, fs });
  const result = await handlers['session.compact']($, { trigger: 'precompute', messages: session(30) }, async () => { throw new Error('no'); });
  assert.ok(result.skip);
  assert.equal(fs.files.size, 0);
});

test('an internal failure runs the built-in summary, announced, with every typed message repeated', async () => {
  const handlers = await loadHandlers();
  const { $ } = fakeHost({ env });
  const broken = session(30);
  Object.defineProperty(broken[3], 'toolUses', { get() { throw new Error('unexpected shape'); } });
  let nativeRan = 0;
  const result = await handlers['session.compact']($, { trigger: 'auto', messages: broken }, async () => { nativeRan += 1; return { messages: [{ role: 'user', text: 'NATIVE SUMMARY', toolUses: [] }] }; });
  assert.equal(nativeRan, 1);
  assert.match(result.messages[0].text, /^OFFLOAD COMPACT: FELL BACK to the built-in summary \(unexpected shape\)/);
  assert.ok(result.messages.some((m) => m.text === 'Fix the login bug in the auth module.'));
  assert.ok(result.messages.some((m) => m.text === 'NATIVE SUMMARY'));
});

test('/offload-recall prints a drawer entry back', async () => {
  const handlers = await loadHandlers();
  const fs = fakeFs();
  const { $ } = fakeHost({ env, fs });
  const compacted = await handlers['session.compact']($, { trigger: 'auto', messages: session(30, { outputChars: 6000 }) }, async () => { throw new Error('no'); });
  const marker = compacted.messages.find((m) => m.text.startsWith('[OFFLOAD moved:')).text.split('\n')[0];
  const pointer = marker.match(/drawer (\S+)\]$/)[1];
  const out = await handlers['command.run:{"command":"offload-recall"}']($, { command: 'offload-recall', args: pointer });
  assert.match(out.text, /"kind": "tool-call"/);
  assert.match(out.text, /RESULT 1 x+/);
  const none = await handlers['command.run:{"command":"offload-recall"}']($, { command: 'offload-recall', args: '/home/me/.claude/offload/drawer/sess-1.jsonl#id=00000000deadbeef' });
  assert.match(none.text, /^No drawer entry/);
  const usage = await handlers['command.run:{"command":"offload-recall"}']($, { command: 'offload-recall', args: '' });
  assert.match(usage.text, /^Usage:/);
});

test('if the compactor itself throws or times out, the built-in summary runs with a first-line notice', async () => {
  const handlers = await loadHandlers();
  assert.equal(typeof handlers['session.compact.catch'], 'function');
  const { $ } = fakeHost({ env });
  const next = async () => ({ messages: [{ role: 'user', text: 'NATIVE SUMMARY', toolUses: [] }] });
  next.called = false;
  next.error = { kind: 'timeout' };
  const result = await handlers['session.compact.catch']($, { trigger: 'auto', messages: session(8) }, next);
  assert.match(result.messages[0].text, /^OFFLOAD COMPACT: FELL BACK to the built-in summary \(the compactor failed: timeout\)/);
  assert.ok(result.messages.some((m) => m.text === 'Now run the tests and tell me what fails.'));
  // after next was already called, its result stands
  const done = async () => 'native result';
  done.called = true;
  assert.equal(await handlers['session.compact.catch']($, { trigger: 'auto', messages: [] }, done), 'native result');
});
