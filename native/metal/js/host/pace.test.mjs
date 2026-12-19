// 나눠 만든 장면이 다 되면 웹 원본이 한 번에 만든 장면과 같은지 본다. node --test js/host/pace.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {createHash} from 'node:crypto'
import {bundle} from './build.mjs'
import {load} from './node.mjs'

const folder=fs.mkdtempSync(path.join(os.tmpdir(),'pace-'))
const build=async(name,options)=>{const file=path.join(folder,name);await bundle(file,options);return fs.readFileSync(file,'utf8')}
const web=await build('web.js',{pace:false}),paced=await build('paced.js')
/** 보이는 물체마다 이름·재질·형상·배치를 글자로 만든다. 만든 순서는 보지 않는다. */
const parts=`(()=>{
  const out=[],world=host.world;world.scene.updateMatrixWorld(true)
  world.scene.traverseVisible(o=>{
    if(!o.isMesh)return
    const g=o.geometry,list=[o.matrixWorld.elements,g.index?.array]
    for(const k of Object.keys(g.attributes).sort())list.push(g.attributes[k].array??g.attributes[k].data?.array)
    let n=g.index?.count??0
    if(g.drawRange.count!==Infinity)list.length=1
    if(o.isInstancedMesh)list.push(o.instanceMatrix.array.subarray(0,o.count*16),o.instanceColor?.array.subarray(0,o.count*3))
    // 먼 도로와 신호등은 처음 컬링할 때의 경계구를 계속 쓴다. 그 순간이 다르면 값도 다르다.
    const s=/^(Distant |Road signals)/.test(o.name)?null:o.boundingSphere??g.boundingSphere
    out.push([o.parent?.name,o.name,o.material.name||o.material.type,o.count,n,g.drawRange.count,s?[...s.center.toArray(),s.radius]:'',list.map(a=>a?hash(a):'')].join())
  })
  return out.sort().join('\\n')
})()`
async function drive(source,ms,trip){
  const box=load(source)
  box.hash=a=>createHash('md5').update(Buffer.from(a.buffer?new Uint8Array(a.buffer,a.byteOffset,a.byteLength):new Uint8Array(new Float64Array(a).buffer))).digest('hex')
  box.pose=JSON.stringify({...trip.pose,date:'2026-03-20'})
  await box.evaluate('host.open(JSON.parse(pose))')
  assert.equal(box.evaluate('host.error'),null)
  if(ms)box.evaluate('host.pace.ms='+ms)
  box.evaluate(`host.sim.phase='driving';host.sim.doors=0;host.sim.speed=20;host.sim.position+=${trip.from};host.frame(0)`)
  for(let d=trip.from;d<trip.to;d+=1){
    box.evaluate('host.sim.position+=1;host.sim.elapsed+=.05;host.frame(0)')
    if(d%20<1)await new Promise(r=>setTimeout(r))
  }
  for(let quiet=0,frames=0;quiet<5;quiet=box.evaluate('host.pending()')?0:quiet+1){
    box.evaluate('host.frame(0)')
    assert(++frames<5000,'끝나지 않음')
  }
  // 멈춘 채로 두 번 더 그려 시간에 따라 움직이는 것의 순서를 맞춘다.
  box.evaluate('host.frame(0);host.frame(0)')
  return box.evaluate(parts).split('\n')
}
const trips={
  '1호선 서울역 → 남영':{pose:{route:'K1',station:'서울역',view:'cab'},from:200,to:650},
  '7호선 자양 밤':{pose:{route:'K7',station:'자양',view:'cab',time:'21:00'},from:100,to:500}
}
for(const [name,trip] of Object.entries(trips))test(name,async()=>{
  const want=await drive(web,0,trip)
  for(const ms of [0,4]){
    const got=await drive(paced,ms,trip)
    // 나눠 만들면 시작한 자리가 몇 m 뒤라, 카메라 자리로 고르는 2 km 밖 건물과 차량만 조금 다르다.
    const near=l=>!ms||!/Seoul distant buildings|Seoul road traffic/.test(l)
    const missing=want.filter(l=>near(l)&&!got.includes(l)),extra=got.filter(l=>near(l)&&!want.includes(l))
    // 건물 칸의 상점과 마당은 만드는 순간 들어와 있던 도로를 따른다. 웹에서도 순서에 따라 달라지므로 몇 칸은 다를 수 있다.
    const tile=l=>/^Seoul -?\d+,-?\d+,/.test(l)&&l.split(',').slice(0,2).join()
    if(ms){
      const tiles=new Set([...missing,...extra].map(tile).filter(Boolean))
      assert(tiles.size<=3,'다른 건물 칸 '+[...tiles].join(' '))
      for(const list of [missing,extra])list.splice(0,Infinity,...list.filter(l=>!tile(l)))
    }
    assert.deepEqual({missing:missing.slice(0,8),extra:extra.slice(0,8)},{missing:[],extra:[]},`pace ${ms}: ${missing.length}개 없음, ${extra.length}개 남음 / ${want.length}`)
  }
})
