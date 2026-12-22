import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import test from 'node:test'
import {fileURLToPath} from 'node:url'

// 백운(네 선로 굴), 녹천, 분당선의 중랑천과 한강 밑.
test('bores are covered outside and free of earth inside on Line 1 and the Bundang line',()=>{
  const run=spawnSync(process.execPath,[fileURLToPath(new URL('../scripts/seoul/audit-tunnel-cover.mjs',import.meta.url)),'--runs','K1','Kd'],{encoding:'utf8'})
  assert.equal(run.status,0,run.stderr)
  assert.equal(run.stdout,'')
  const sum=JSON.parse(run.stderr.split('\n').find(l=>l.startsWith('{')))
  assert.ok(sum.covered>1000)
  assert.equal(sum.exposed,0)
  assert.equal(sum.buried,0)
})
