import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {sharedRoute} from '../src/seoul/track-spacing.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {Batch} from '../src/scene/geometry.ts'
import {belowConcourse,openStation} from '../src/scene/openStation.ts'
import {switches} from '../src/scene/turnout.ts'

const routes=[1,-1].map(dir=>{
  const {plan,tracks}=departure(db,'K7',dir===1?0:db.K7.stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
})

test('Jangam uses the same platform face and the mapped single road through the depot turnout',()=>{
  for(const c of routes){
    const s=c.stations.find(s=>s.stop.code==='709'),at=t=>s.d+t*c.dir
    assert.equal(s.layout,'stacked')
    assert.equal(s.platform,'1')
    assert.equal(c.doorSide(s),-c.dir)
    for(const t of [-85,0,85,110,170,219]){
      assert.ok(sharedRoute(c,at(t)))
      assert.equal(gapAt(c,at(t)),0)
    }
    assert.ok(!sharedRoute(c,at(220)))
    assert.ok(gapAt(c,at(280))>1&&gapAt(c,at(280))<3)
    assert.equal(gapAt(c,at(345)),3.86)
    const b=new Batch(c,{}),motors=[]
    b.sweep=()=>{}
    b.box=(key,d)=>{if(key==='cement')motors.push((d-s.d)*c.dir)}
    switches(b,s.d-450,s.d+450,d=>gapAt(c,d),d=>sidingAt(c,d))
    assert.equal(motors.length,1)
    assert.ok(motors[0]>219&&motors[0]<250)
  }
})

test('Line 7 depot workshops stay fixed and Dobongsan has one roof over two side platforms',()=>{
  const halls=[]
  for(const c of routes)for(const code of ['709','710']){
    const st=c.stations.find(s=>s.stop.code===code),e=st.edge
    assert.ok(st.outside)
    assert.equal(st.siding,undefined)
    assert.equal(belowConcourse(st),code==='710')
    const gap=gapAt(c,st.d),roads=code==='709'?[0]:[0,gap]
    const aprons=code==='709'?[{left:st.side>0?e:-e-st.width,right:st.side>0?e+st.width:-e,fence:st.side}]:
      [{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
    if(code==='710'){
      assert.equal(c.doorSide(st),1)
      assert.equal(gap,3.86)
    }
    const b=new Batch(c,{}),workshops=[]
    let crown=0
    b.add=(_,key,matrix)=>assert.ok(matrix.elements.every(Number.isFinite),key)
    b.block=(key,x,y,z,w,h,l)=>{if(key==='cement')workshops.push([x,y,z,w,h,l])}
    b.sweep=(key,a,z,profile)=>{
      if(key==='glass')crown=Math.max(crown,...profile.map(p=>p[1]))
    }
    b.box=(key,d,x,y,w,h)=>{
      if(y+h/2<=.15||y-h/2>=4.25)return
      for(const q of roads)assert.ok(Math.abs(x-q)-w/2>=c.line.train.width/2-.001,code+' '+key+' at '+x)
    }
    openStation(b,st,aprons,{korail:false,ads:[],nameFor:()=>''},c.line.train.floor-.026,gap,()=>{})
    if(code==='709'){
      assert.equal(workshops.length,4)
      halls.push(workshops)
    }else assert.ok(crown>9.5&&crown<10.5)
  }
  assert.deepEqual(halls[0],halls[1])
})
