// Shared builders for the offload-compact tests.
export function toolPair(n, outputChars = 4000, tool = 'Read') {
  const id = `toolu_${String(n).padStart(3, '0')}`;
  return [
    { role: 'assistant', text: `Looking at file ${n}.`, handle: `h-a-${n}`, toolUses: [{ tool_use_id: id, tool, input: { file_path: `/src/file${n}.js` }, text: undefined }] },
    { role: 'user', text: '', handle: `h-u-${n}`, toolUses: [], toolResults: [{ tool_use_id: id, text: `RESULT ${n} ` + 'x'.repeat(outputChars), isError: false }] },
  ];
}

/** first typed message, then `pairs` tool pairs, then the closing typed request and a short reply tail. */
export function session(pairs, { outputChars = 4000, typedEvery = 0 } = {}) {
  const m = [{ role: 'user', text: 'Fix the login bug in the auth module.', handle: 'h-first', toolUses: [] }];
  for (let i = 1; i <= pairs; i++) {
    m.push(...toolPair(i, outputChars));
    if (typedEvery && i % typedEvery === 0) m.push({ role: 'user', text: `typed note ${i}`, toolUses: [] });
  }
  m.push({ role: 'user', text: 'Now run the tests and tell me what fails.', handle: 'h-last', toolUses: [] });
  return m;
}

export function fakeFs() {
  const files = new Map();
  const log = [];
  return {
    files,
    log,
    exists: async (p) => files.has(p),
    size: async (p) => new TextEncoder().encode(files.get(p) ?? '').length,
    read: async (p) => files.get(p),
    write: async (p, t) => { log.push(['write', p]); files.set(p, t); },
    rename: async (a, b) => { log.push(['rename', a, b]); files.set(b, files.get(a)); files.delete(a); },
  };
}

/** A fake mods API `$` with the calls the hook makes. */
export function fakeHost({ env = {}, post, fs = fakeFs(), failWrite = false } = {}) {
  const calls = { ui: [], fetch: [], fs };
  const $ = {
    env: { get: async (k) => env[k] },
    session: { id: async () => 'sess-1' },
    ui: { log: (t) => calls.ui.push(['log', t]), toast: (t) => calls.ui.push(['toast', t]) },
    http: {
      fetch: async (url, init) => {
        calls.fetch.push([url, init]);
        if (!post) throw new Error('connect ECONNREFUSED');
        return post(JSON.parse(init.body));
      },
    },
    fs: {
      exists: (p) => fs.exists(p),
      stat: async (p) => ({ size: await fs.size(p) }),
      read: (p) => fs.read(p),
      write: async (p, t) => { if (failWrite) throw new Error('EACCES: permission denied'); calls.ui.push(['fs.write', p]); return fs.write(p, t); },
      rename: (a, b) => fs.rename(a, b),
      list: async () => [],
    },
    command: { register: async () => {} },
  };
  return { $, calls };
}

/** Register the module with a recorder instead of the host and return the handlers by event name. */
export async function loadHandlers() {
  const { register } = await import('../hooks/compact.js');
  const handlers = {};
  register((name, a, b) => {
    const handler = typeof a === 'function' ? a : b;
    const matcher = typeof a === 'function' ? undefined : a;
    const key = matcher ? `${name}:${JSON.stringify(matcher)}` : name;
    handlers[key] = handler;
    return { catch: (fn) => { handlers[key + '.catch'] = fn; } };
  });
  return handlers;
}

export const okResponse = (probByCall) => (body) => {
  const answers = {};
  Object.keys(body.questions).forEach((q, n) => {
    const p = probByCall({ input: body.questions[q].instructions }, n);
    answers[q] = { type: 'choice', choice: p >= 0.5 ? 'a' : 'b', probabilities: { a: p, b: 1 - p }, confidence: 0.5 };
  });
  return { ok: true, status: 200, text: JSON.stringify({ model: 'laya', answers }) };
};

/** The tool call number a fake answer keys on, read from the state line the request carries. */
export const callNumber = (c) => Number(/file(\d+)/.exec(c.input)[1]);
