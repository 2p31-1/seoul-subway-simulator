import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformExits,underpassDrop} from '../src/scene/platform-access.ts'

function platform(dir){
  const {plan,tracks}=departure(db,'K2',0,dir)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(p=>p.stop.code==='237')
  const model=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  const {batch,aprons,gap,floor,labels}=model
  const boxes=[],sweeps=[],faces=[]
  batch.add=(_,key,matrix)=>assert.ok(matrix.elements.every(Number.isFinite),key)
  const box=batch.box.bind(batch),face=batch.face.bind(batch)
  batch.box=(...args)=>{
    const [key,d,x,y,w,h,l,color]=args
    boxes.push({key,d,x,y,w,h,l,color})
    box(...args)
  }
  batch.face=(...args)=>{
    const [key,d,x,y,w,h,yaw]=args
    faces.push({key,d,x,y,w,h,yaw})
    face(...args)
  }
  batch.sweep=(key,a,z,points,color)=>{
    const xs=points.map(([x])=>x),ys=points.map(([,y])=>y)
    sweeps.push({key,a,z,color,left:Math.min(...xs),right:Math.max(...xs),low:Math.min(...ys),high:Math.max(...ys)})
  }
  model.platform()
  model.canopy()
  batch.registerExits(st,gap,aprons)
  return {st,aprons,gap,floor,labels,boxes,sweeps,faces,exits:platformExits(c,st)}
}

for(const dir of [1,-1])test('Dangsan upper platform and lower hall stay connected, direction '+dir,()=>{
  const {st,aprons,floor,gap,labels,boxes,sweeps,faces,exits}=platform(dir)
  assert.equal(aprons.length,2)
  assert.equal(exits.length,2)
  for(const offset of [-44,44]){
    const d=st.d+dir*offset
    const exit=exits.find(e=>Math.abs(e.d-(d-dir*7))<.01)
    assert.ok(exit,'stair mouth stays at the same physical end of the stairwell')
    assert.equal(exit.steps,38)
    assert.ok(Math.abs(exit.endY-(floor-underpassDrop))<.001)
    assert.ok(faces.some(p=>p.key===labels.exit&&Math.abs(p.d-exit.d)<.3&&Math.cos(p.yaw)*dir>0))
    for(const {left,right} of aprons){
      const x=(left+right)/2
      const spans=sweeps.filter(s=>s.a<d&&s.z>d&&s.left<x&&s.right>x)
      assert.ok(!spans.some(s=>s.high>floor-underpassDrop+.1&&s.low<=floor),'no slab across steps')
      assert.ok(spans.some(s=>s.key==='granite'&&Math.abs(s.high-exit.endY)<.01),'2F landing')
    }
  }
  const roof=sweeps.filter(s=>s.low>5&&s.a<=st.d-st.half&&s.z>=st.d+st.half)
  assert.equal(roof.filter(s=>s.key==='glass').length,2)
  for(const x of [0,gap])assert.ok(roof.some(s=>s.key==='base'&&s.left<x&&s.right>x&&s.low>6.4))
  for(const {left,right,fence} of aprons){
    const wall=fence<0?left:right
    assert.ok(roof.some(s=>s.key==='glass'&&s.left>left&&s.right<right))
    const far=fence!==st.side
    const name=faces.find(p=>p.key===labels.nameFor(far)&&Math.abs(p.x-wall)<.4&&Math.sin(p.yaw)*fence<0)
    assert.ok(name)
    const map=far?labels.farHangang:labels.hangang
    assert.ok(map&&faces.some(p=>p.key===map&&Math.abs(p.d-name.d)<2&&Math.abs(p.x-wall)<.4&&p.y<name.y))
    const guide=far?labels.farPlatform:labels.platform
    assert.ok(guide&&faces.some(p=>p.key===guide&&p.x>left&&p.x<right&&p.w>3.4))
    assert.ok(boxes.some(b=>b.key==='base'&&Math.abs(b.x-wall)<1&&b.l>1.8&&Math.abs(b.y-floor-.445)<.01))
    assert.ok(!boxes.some(b=>b.w>.2&&b.h>1.8&&b.y-b.h/2<=floor+.1&&b.y>floor&&
      Math.abs(b.x-wall)>1.25&&Math.abs(b.x-wall)<4.85&&Math.abs(b.d-st.d)<27),'clear central walkway')
  }
})
