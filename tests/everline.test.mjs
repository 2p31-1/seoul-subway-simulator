import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {everline,everlineStation,everlineUpper,everlineWell} from '../src/scene/stations/everline.ts'
import {accesses,footbridges} from '../src/scene/stations/everline-access.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {gapAt} from '../src/scene/way.ts'

const labels={nameFor:()=>'name',ads:['ad'],exit:'exit',led:'led',platform:'platform',pole:'pole',exterior:'exterior',pylon:'pylon'}
const stops=db.Kk.stops
function course(dir){
  const {plan,tracks}=departure(db,'Kk',dir===1?0:stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
function record(c,st){
  const gap=gapAt(c,st.d),e=st.edge
  const aprons=st.side>0?[{left:e,right:gap-e,fence:0}]:
    [{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}})
  const calls={box:[],pole:[],sweep:[],rod:[],face:[],quad:[]}
  for(const [method,list] of Object.entries(calls))b[method]=(...args)=>list.push(args)
  let stairs=0
  const f=c.line.train.floor-.026
  everlineStation(b,st,aprons,labels,f,gap,()=>stairs++)
  return {...calls,stairs,f,gap}
}

for(const dir of [1,-1])test(`EverLine halls leave both guideways clear, direction ${dir}`,()=>{
  const c=course(dir),stations=c.stations.filter(st=>everline(c,st))
  assert.equal(stations.length,15)
  assert.ok(stations.every(st=>st.layout===(st.stop.code==='Y110'?'island':'side')))
  for(const st of stations){
    const id=st.stop.code,r=record(c,st),half=c.line.train.width/2+.2,height=3.9
    // Anything between the rail level and the top of the clearance audit's box.
    for(const axis of [0,r.gap]){
      for(const [key,d,x,y,w,h,l] of r.box)
        // The wall behind the buffers at Giheung closes both roads.
        if(!(id==='Y110'&&(st.d-d)*dir>20)&&y+h/2>.2&&y-h/2<height)assert.ok(Math.abs(x-axis)-w/2>=half,`${id} ${key} box ${x} ${y} at ${d-st.d}`)
      for(const [key,d,x,y,radius,h] of r.pole)
        if(y+h/2>.2&&y-h/2<height)assert.ok(Math.abs(x-axis)-radius>=half,`${id} ${key} pole ${x} at ${d-st.d}`)
    }
    // The stairs go down at thirteen stops and up at the two terminal halls.
    assert.equal(r.stairs,everlineUpper(st)?0:2,id)
    // Station lettering faces outwards on both sides.
    assert.equal(r.face.filter(([key])=>key==='exterior').length,2,id)
    // The name is shown on both platforms.
    assert.ok(r.face.filter(([key])=>key==='name').length>=4,id)
    for(const list of [r.box,r.pole,r.face])for(const args of list)
      for(const v of args)if(typeof v==='number')assert.ok(Number.isFinite(v),id)
  }
})

test('plain EverLine roofs rise towards Everland in both directions',()=>{
  for(const dir of [1,-1]){
    const c=course(dir)
    for(const id of ['Y114','Y118']){
      const st=c.stations.find(s=>s.stop.code===id),{sweep}=record(c,st)
      const light=sweep.find(([key,,,points,color])=>key==='glass'&&points.length===3&&color===0xe4eff0)
      assert.ok(light,id)
      const at=light.at(-1),mid=light[3][1][0]
      const [west,east]=[at(st.d-10*dir,mid,0),at(st.d+10*dir,mid,0)]
      if(id==='Y114')assert.ok(east>west+.5,`${id} ${west} ${east}`)
      else assert.equal(east,west)
    }
  }
})

test('halls over streets stand on piers and keep their own window bands',()=>{
  const c=course(1),of=id=>record(c,c.stations.find(s=>s.stop.code===id))
  for(const id of ['Y118','Y119','Y120','Y121'])assert.equal(of(id).box.filter(([key,,,y])=>key==='column'&&y<-6.2).length,6,id)
  const band=id=>of(id).sweep.filter(([key,,,,color])=>key==='glass'&&color===0x7d9da0).map(([,a,z])=>z-a)
  assert.deepEqual(band('Y114'),[])
  assert.ok(band('Y121')[0]>band('Y118')[0]&&band('Y118')[0]>band('Y119')[0])
})

test('mapped exits have stairs, lifts and pylons outside the guideways in both directions',()=>{
  for(const dir of [1,-1]){
    const c=course(dir)
    for(const [id,list] of Object.entries(accesses)){
      const st=c.stations.find(s=>s.stop.code===id),side=st.edge+st.width
      vergeLand.set(c,{plantingClear:()=>true,ground:()=>c.frame(st.d).y-10})
      const r=record(c,st)
      const boards=r.face.filter(([key])=>key==='pylon')
      // Bopyeong and Jiseok have one more at the far end of the footbridge.
      assert.equal(boards.length,2*list.length+(footbridges[id]?2:0),id)
      const steps=r.box.filter(([key,,x,,w,h,l])=>key==='granite'&&h===.18&&l===.3)
      assert.ok(steps.length>=8*list.length,`${id} ${steps.length}`)
      for(const [,,x,,w] of steps)assert.ok(x+w/2<-side||x-w/2>r.gap+side,`${id} step ${x}`)
      // The mapped side changes with the direction of travel.
      for(const o of list)assert.ok(boards.some(([,d,x])=>(x>r.gap/2?1:-1)===o.side*dir&&(d-st.d)*dir*o.run>o.at*o.run),id)
    }
  }
})

test('end stairs stand beyond the Everland end and keep clear of both guideways',()=>{
  for(const dir of [1,-1]){
    const c=course(dir),half=c.line.train.width/2+.2
    for(const id of ['Y112','Y119','Y121','Y122','Y123']){
      const st=c.stations.find(s=>s.stop.code===id)
      vergeLand.set(c,{plantingClear:()=>true,ground:()=>c.frame(st.d).y-10})
      const r=record(c,st),steps=r.box.filter(([key,,,,w,h])=>key==='steel'&&w===1.04&&h===.045)
      assert.equal(steps.length,64,id)
      for(const [,d,x,y,w,,l] of steps){
        assert.ok((d-st.d)*dir>20,`${id} step at ${d-st.d}`)
        assert.ok(y<r.f+.1)
        assert.ok([0,r.gap].every(axis=>Math.abs(x-axis)-w/2>=half),`${id} step ${x} ${l}`)
      }
      // Only Gojin meets the street here. The others end a footbridge.
      assert.equal(r.face.filter(([key])=>key==='pylon').length-2*(accesses[id]??[]).length,id==='Y121'||footbridges[id]?2:0,id)
    }
  }
})

test('footbridges leave from the mapped side in both directions and come down to the street',()=>{
  for(const [id,route] of Object.entries(footbridges))for(const dir of [1,-1]){
    const c=course(dir),st=c.stations.find(s=>s.stop.code===id),[t,q]=route.at(-1)
    vergeLand.set(c,{plantingClear:()=>true,ground:()=>c.frame(st.d).y-10})
    const r=record(c,st),far=r.face.filter(([key,d,x])=>key==='pylon'&&Math.abs((d-st.d)*dir-t)<.5&&Math.abs(x)>q-8)
    assert.equal(far.length,2,id)
    for(const [,,x,y] of far){
      assert.equal(Math.sign(x),dir)
      assert.ok(y<-4,id)
    }
  }
})

test('an escalator goes down inside the floor opening beside the stairs',()=>{
  for(const dir of [1,-1]){
    const c=course(dir)
    for(const st of c.stations){
      const id=st.stop.code,r=record(c,st)
      const steps=r.box.filter(([key,,,,w,h])=>key==='rubber'&&w===.84&&h===.32)
      const well=everlineWell(c,st,1)
      if(!well){assert.ok(['Y111','Y124'].includes(id)||!steps.length,id);continue}
      assert.ok(['Y112','Y113','Y114','Y115','Y116','Y119','Y121','Y122'].includes(id))
      for(const s of [-1,1]){
        const mid=s<0?-st.edge-st.width/2:r.gap+st.edge+st.width/2,[l,q]=everlineWell(c,st,s)
        const side=steps.filter(([,,x])=>Math.sign(x-r.gap/2)===s)
        assert.equal(side.length,30,id)
        for(const [,d,x,,w,,len] of side){
          assert.ok(x-w/2>mid+l&&x+w/2<mid+q,`${id} ${x-mid}`)
          assert.ok(d-len/2>st.d-7&&d+len/2<st.d+7,`${id} ${d-st.d}`)
        }
        // Room to walk on the track side, and a strip of floor by the windows.
        assert.ok(st.width/2+(s>0?l:-q)>1.4&&st.width/2-(s>0?q:-l)>.5,id)
      }
    }
  }
})
