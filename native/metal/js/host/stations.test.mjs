// 여러 역이 함께 쓰는 캔버스(표면 무늬, 접지 그림자, 바닥 반사)는 역 사이에서 묶음에서 빠졌다가
// 다음 역에서 다시 실린다. 앱은 명령으로 캔버스를 그리므로 그때 처음부터의 명령이 모두 있어야 한다.
//   node --test native/metal/js/host/stations.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {bundle} from './build.mjs'
import {load} from './node.mjs'

const folder=fs.mkdtempSync(path.join(os.tmpdir(),'scene-stations-')),file=path.join(folder,'host.js')
await bundle(file)
const source=fs.readFileSync(file,'utf8')
fs.rmSync(folder,{recursive:true})
const parse=b=>{const d=Buffer.from(b);return JSON.parse(d.toString('utf8',16,16+d.readUInt32LE(4)))}

test('역을 떠났다가 다음 역에서 다시 쓰는 캔버스',async()=>{
  const box=load(source)
  box.pose=JSON.stringify({route:'K5',station:'여의도',view:'front',date:'2026-03-20'})
  await box.evaluate('host.open(JSON.parse(pose))')
  assert.equal(box.evaluate('host.error'),null)
  const first=new Map(),gone=new Set(),again=[]
  const take=p=>{
    for(const i of p.image)if(i.kind==='canvas'){
      // 빈 묶음은 캔버스를 지운다는 뜻이 된다.
      assert.ok(!i.reset||i.ops.length,`빈 캔버스 ${i.id} (${i.width}x${i.height}), 묶음 ${p.seq}`)
      if(gone.delete(i.id))again.push([i,first.get(i.id)]);else if(!first.has(i.id))first.set(i.id,i.ops.length)
    }
    for(const i of p.removed.image)gone.add(i)
  }
  take(parse(box.evaluate('host.take()')))
  // 초속 20 m, 60분의 1초 간격으로 다음 다음 역까지 간다.
  const ahead=box.evaluate('host.sim.course.stations.filter(s=>s.d>host.sim.position)[1].d-host.sim.position')
  for(let i=0;i<ahead*3;i++){
    if(i%20===0)await new Promise(r=>setTimeout(r,1))
    box.now=1e7+i*1000/60
    take(parse(box.evaluate('host.sim.position+=1/3;host.sim.speed=20;host.sim.elapsed+=1/60;host.frame(0,now)')))
  }
  assert.ok(again.length,'다시 쓰인 캔버스가 없어 시험이 되지 않음')
  for(const [i,count] of again)assert.ok(i.reset&&i.ops.length>=count,`캔버스 ${i.id}의 명령 ${count} → ${i.ops.length}`)
  assert.deepEqual([...box.evaluate('host.errors')],[])
})
