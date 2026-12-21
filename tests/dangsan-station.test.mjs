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
  for(const movable of [model.slideA,model.slideB,model.steps])movable.add=batch.add
  model.platform()
  model.platformDoors()
  model.canopy()
  batch.registerExits(st,gap,aprons)
  return {st,aprons,gap,floor,labels,boxes,sweeps,faces,exits:platformExits(c,st)}
}

for(const dir of [1,-1])test('Dangsan upper platform and lower hall stay connected, direction '+dir,()=>{
  const {st,aprons,floor,gap,labels,boxes,sweeps,faces,exits}=platform(dir)
  assert.equal(aprons.length,2)
  assert.equal(exits.length,3)
  const steps=boxes.filter(b=>b.key==='granite'&&b.w===2.65)
  assert.equal(steps.length,32*6)
  assert.equal(steps.filter(b=>Math.abs(b.y+b.h/2-(floor-underpassDrop))<.01).length,6)
  for(const [offset,step] of [[-47.5,1],[32,1],[52,-1]]){
    const d=st.d+dir*offset,walk=step*dir
    const exit=exits.find(e=>Math.abs(e.d-(d-walk*7))<.01)
    assert.ok(exit,'stair mouth stays at the same physical end of the stairwell')
    assert.equal(exit.steps,38)
    assert.ok(Math.abs(exit.endY-(floor-underpassDrop))<.001)
    assert.ok(faces.some(p=>p.key===labels.exit&&Math.abs(p.d-exit.d)<.3&&Math.cos(p.yaw)*walk>0))
    for(const {left,right,fence} of aprons){
      const wall=fence<0?left:right,x=wall+fence*1.32
      const spans=sweeps.filter(s=>s.a<d&&s.z>d&&s.left<x&&s.right>x)
      assert.ok(!spans.some(s=>s.high>exit.endY+.1&&s.low<=floor),'no slab across steps')
      assert.ok(boxes.some(b=>b.key==='cement'&&Math.abs(b.y+b.h/2-exit.endY)<.01&&
        Math.abs(b.x-x)<.02&&Math.abs(b.d-exit.endD)<b.l/2),'2F landing under the last step')
      const mouth=d-walk*8.18,landing=d+walk*8.18
      for(const [at,y] of [[mouth,floor],[landing,exit.endY]]){
        assert.ok(!sweeps.some(s=>s.a<at&&s.z>at&&s.high>y+.08&&s.low<y+2&&
          s.left<wall+.04&&s.right>wall-.04),'clear path through the annex to the main floor')
        assert.ok(!boxes.some(b=>Math.abs(b.d-at)<b.l/2&&Math.abs(b.x-wall)<b.w/2&&
          b.y+b.h/2>y+.08&&b.y-b.h/2<y+2),'no post across the annex')
      }
    }
  }
  const roof=sweeps.filter(s=>s.low>5&&s.a<=st.d-st.half&&s.z>=st.d+st.half)
  assert.equal(roof.filter(s=>s.key==='dangsan-skylight').length,2)
  for(const x of [0,gap])assert.ok(roof.some(s=>s.key==='base'&&s.left<x&&s.right>x&&s.low>6.4))
  for(const {left,right,fence} of aprons){
    const wall=fence<0?left:right
    assert.ok(roof.some(s=>s.key==='dangsan-skylight'&&s.left>left&&s.right<right))
    const inner=fence*dir<0
    const portal=st.d-dir*34
    assert.ok(!sweeps.some(s=>s.a<portal&&s.z>portal&&s.low<floor+1.8&&s.high>floor+.08&&
      s.left<wall+.15&&s.right>wall-.15),'clear opening at Line 9 passage')
    const turn=st.d-dir*37.5,passage=wall+fence*5.42
    assert.ok(!boxes.some(b=>Math.abs(b.d-turn)<b.l/2&&Math.abs(b.x-passage)<b.w/2&&
      b.y+b.h/2>floor+.08&&b.y-b.h/2<floor+2),'level turn into transfer passage')
    const escalator=boxes.filter(b=>b.color===0xe2ad3f&&Math.abs(b.x-passage)<.01)
    assert.equal(escalator.length,20)
    for(let i=1;i<escalator.length;i++){
      assert.ok(escalator[i].y<escalator[i-1].y)
      assert.ok((escalator[i].d-escalator[i-1].d)*dir<0)
    }
    const outerVendors=boxes.filter(b=>b.color===0x226645&&Math.abs(b.x-wall)<1)
    assert.equal(outerVendors.length,inner?0:2)
    assert.ok(faces.some(p=>p.key===labels.dangsanTransfer&&Math.abs(p.d-portal)<2&&Math.abs(p.x-wall)<.2))
    assert.equal(boxes.some(b=>b.color===0x399964&&Math.abs(b.x-wall)<5),inner)
    const panels=boxes.filter(b=>b.color===0x686d6e&&b.x>left&&b.x<right)
    const centres=panels.map(p=>Math.round(dir*(p.d-st.d))).sort((a,b)=>a-b)
    assert.deepEqual(centres,inner?[-60,-50,-40,-30,20,30,40]:[-60,-50,-40,-30,-20,-10,40])
    assert.ok(panels.every(p=>p.h===1.472&&(p.l===3.336||p.l===2.537)))
    for(const p of panels){
      const ad=faces.find(a=>Math.abs(a.d-p.d)<.01&&Math.abs(a.x-p.x)<.1&&labels.ads.includes(a.key))
      assert.ok(ad&&Math.sin(ad.yaw)*fence>0&&ad.w<p.l)
      assert.ok(!boxes.some(b=>b.key==='base'&&b.color===0x414344&&Math.abs(b.x-p.x)<.21&&
        Math.abs(b.d-p.d)<(p.l+b.l)/2),'poster frame does not cross a door jamb')
    }
    const far=fence!==st.side
    const header=far?labels.farHeader:labels.header
    assert.equal(faces.filter(p=>p.key===header&&p.x>left&&p.x<right).length,20)
    const name=faces.find(p=>p.key===labels.nameFor(far)&&Math.abs(p.x-wall)<.4&&Math.sin(p.yaw)*fence<0)
    assert.ok(name)
    const map=far?labels.farHangang:labels.hangang
    assert.ok(map&&faces.some(p=>p.key===map&&Math.abs(p.d-name.d)<2&&Math.abs(p.x-wall)<.4&&p.y<name.y))
    const guide=far?labels.farPlatform:labels.platform
    assert.ok(guide&&faces.some(p=>p.key===guide&&p.x>left&&p.x<right&&p.w>3.4))
    assert.ok(boxes.some(b=>b.key==='base'&&Math.abs(b.x-wall)<1&&b.l>1.8&&Math.abs(b.y-floor-.445)<.01))
    assert.equal(boxes.some(b=>b.color===0xbdbcb6&&Math.abs(b.x-wall)<3),inner,'cleaning room')
    const lifts=boxes.filter(b=>b.color===0x427866&&Math.abs(b.x-wall)<3)
    assert.equal(lifts.length,2)
    assert.ok(lifts.some(b=>Math.abs(b.d-st.d-50*dir)<.01&&(wall-b.x)*fence>1))
    assert.ok(lifts.some(b=>Math.abs(b.d-st.d+88.92*dir)<.01&&(wall-b.x)*fence<0))
    assert.ok(!boxes.some(b=>b.w>.2&&b.h>1.8&&b.y-b.h/2<=floor+.1&&b.y>floor&&
      (wall-b.x)*fence+b.w/2>3.05&&(wall-b.x)*fence-b.w/2<4.85),'clear through lane along the PSDs')
  }
})
