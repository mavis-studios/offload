import { expect, test } from 'claude-code/testing'

// The host-side test: the real hooks module, a fake conversation, every host call stubbed.
const messages: any[] = [{ role: 'user', text: 'Fix the login bug in the auth module.', toolUses: [] }]
for (let i = 1; i <= 20; i++) {
  const id = 'toolu_' + String(i).padStart(3, '0')
  messages.push({ role: 'assistant', text: 'Reading file ' + i, toolUses: [{ tool_use_id: id, tool: 'Read', input: { file_path: '/src/f' + i + '.js' } }] })
  messages.push({ role: 'user', text: '', toolUses: [], toolResults: [{ tool_use_id: id, text: 'RESULT ' + i + ' ' + 'x'.repeat(8000), isError: false }] })
}
messages.push({ role: 'user', text: 'Now run the tests and tell me what fails.', toolUses: [] })

test('session.compact moves old tool results to the drawer and announces it', async ($, on) => {
  const written = new Map<string, string>()
  on('session.id', () => ({ value: 'test-session' }))
  on('env.get', ($, e) => ({ value: ({ HOME: '/home/me', OFFLOAD_COMPACT_CAP: '20000' } as any)[e.name ?? e.key] }))
  on('http.fetch', () => ({ deny: 'Ollama is not running' }))
  on('fs.exists', ($, e) => ({ value: written.has(e.path) }))
  on('fs.write', ($, e) => { written.set(e.path, e.data ?? e.text); return { value: undefined } })
  on('ui.log', () => ({ value: undefined }))
  on('ui.toast', () => ({ value: undefined }))
  on('session.compact', () => ({ skip: 'the built-in summary must not run' }))

  const result: any = await $.session.compact({ trigger: 'auto', messages })
  expect(result.messages[0].text.split('\n')[0]).toMatch(/^OFFLOAD COMPACT: kept \d+ tool results, moved \d+ to the drawer \(\/home\/me\/\.claude\/offload\/drawer\/test-session\.jsonl\); Laya unavailable, rules only$/)
  expect(written.has('/home/me/.claude/offload/drawer/test-session.jsonl')).toBe(true)
})
