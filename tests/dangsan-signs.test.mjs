import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {signs} from '../src/scene/signs.ts'
import {makeCanvas,pathClass} from '../native/metal/js/host/canvas.js'

// Record drawing commands without a browser. This also exercises the first
// and last platform on a loop that starts at the interchange.
globalThis.document={documentElement:{lang:'ko'},createElement:()=>makeCanvas()}
globalThis.Path2D=pathClass()
const net=seoulNetwork(db)
const from=net.K2.stops.findIndex(stop=>stop.code==='237')
for(const dir of [1,-1])test('Dangsan window, park and exit signs, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'K2',from,dir)
  const course=new Course(plan.line,dir,tracks)
  const platforms=course.stations.filter(st=>st.stop.code==='237')
  assert.equal(platforms.length,2)
  for(const st of platforms){
    const images=new Map()
    const kit={
      sign(key,map){images.set(key,map.image)},
      material(key){return images.get(key)},
      has:key=>images.has(key)
    }
    const jobs=[]
    const labels=signs(kit,course,st,net,jobs)
    for(const job of jobs)job()
    const ops=key=>images.get(key).recorder.log
    const texts=key=>ops(key).filter(op=>op[0]==='fillText').map(op=>op[1])
    for(const far of [false,true]){
      const inner=far?dir===-1:dir===1
      const name=labels.nameFor(far)
      assert.equal(images.get(name).alphaTest,.48)
      const names=texts(name).filter(t=>t==='합정'||t==='영등포구청')
      assert.deepEqual(names,inner?['합정','영등포구청']:['영등포구청','합정'])
      const header=texts(far?labels.farHeader:labels.header)
      assert.deepEqual(header.filter(t=>t==='합정'||t==='영등포구청'),names.toReversed())
      const guide=texts(far?labels.farPlatform:labels.platform)
      assert.ok(guide.includes('나가는 곳'))
      assert.ok(guide.some(t=>t.startsWith(names[0])))
      if(!inner)assert.ok(guide.some(t=>t.endsWith('선릉')))
      const park=far?labels.farHangang:labels.hangang
      assert.ok(texts(park).includes('4번 출구 방면'))
      assert.equal(ops(park).find(op=>op[0]==='rotate')[1],inner?Math.PI:0)
    }
    assert.notEqual(labels.header,labels.farHeader)
    assert.ok(texts(labels.warning).includes('발빠짐 주의!'))
    const transfer=texts(labels.dangsanTransfer)
    for(const text of ['9','개화 · 김포공항','여의도 · 중앙보훈병원','갈아타는 곳'])assert.ok(transfer.includes(text))
    assert.deepEqual(texts(labels.exterior),['당산','Dangsan'])
  }
})
