import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {hallHoles} from '../src/scene/concourse.ts'
import {platformExits} from '../src/scene/platform-access.ts'

function build(code,dir){
  const {plan,tracks}=departure(db,'Kl',dir===1?0:db.Kl.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(p=>p.stop.code===code)
  const model=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{}),boxes=[]
  const box=model.batch.box.bind(model.batch)
  model.batch.box=(...a)=>{boxes.push(a);box(...a)}
  model.platform();model.furniture();model.canopy()
  model.batch.registerExits(st,model.gap,model.aprons)
  return {c,st,model,boxes,hall:model.hall}
}
test('Four Ui line stations have a hall open to the platform',()=>{
  const {plan,tracks}=departure(db,'Kl',0,1)
  for(const {stop:{code}} of new Course(plan.line,1,tracks).stations){
    const {hall}=build(code,1)
    assert.equal(!!hall?.open,['S115','S116','S117','S118'].includes(code),code)
  }
})
test('Both flights of the open stairs meet the hall without low beams over the walkway',()=>{
  for(const code of ['S115','S118'])for(const dir of [-1,1]){
    const {c,st,model,boxes,hall}=build(code,dir),f=model.floor
    const exits=platformExits(c,st)
    assert.equal(exits.length,2)
    for(const e of exits){assert.equal(e.steps,17);assert.ok(Math.abs(e.endY-f-17*.157)<1e-6)}
    const {middle,reach}=hall.open
    const tread=boxes.filter(([k,d,x,,w,,l])=>k==='base'&&Math.abs(d-middle)<.01&&Math.abs(w-.294)<.001&&l>1.9&&x<0).map(([,,x,y,,h])=>[x,y+h/2]).sort((p,q)=>p[0]-q[0])
    assert.equal(tread.length,10)
    let last=f+17*.157
    for(const [,y] of tread){assert.ok(Math.abs(y-last-.157)<1e-6);last=y}
    assert.ok(Math.abs(last-hall.y)<1e-6)
    assert.ok(Math.abs(tread[9][0]+.146-hall.left-reach)<.01)
    // The way along the doors stays clear of the flight that crosses it.
    for(const [,d,x,y,w,h,l] of boxes){
      if(Math.abs(d-middle)>1.2+l/2||x+w/2<hall.left+2.7||x-w/2>-1.6||y-h/2>f+3||y+h/2<f+.3)continue
      assert.ok(y-h/2>f+2.2,`${code} ${dir}: ${[d-st.d,x,y,w,h,l]}`)
    }
    const holes=hallHoles(hall)
    assert.ok(holes[0][1]<-model.st.edge&&holes[1][0]>model.gap+model.st.edge)
  }
})
test('Plain flights of four more Ui stations reach their hall, and gates at platform level get none',()=>{
  for(const code of ['S110','S119','S121','S122'])for(const dir of [-1,1]){
    const {c,st,model,boxes,hall}=build(code,dir)
    assert.equal(hall.flights.length,2,code)
    const [exit]=platformExits(c,st),f=hall.flights[0]
    assert.ok(exit.steps===f.count&&Math.abs(exit.endY-hall.y)<1e-6,code)
    for(const {x} of hall.flights){
      const tops=boxes.filter(([k,,bx,,w,,l])=>k==='base'&&Math.abs(bx-x)<1e-6&&w===2&&l===.294).map(([,,,y,,h])=>y+h/2)
      assert.equal(tops.length,f.count);assert.ok(Math.abs(Math.max(...tops)-hall.y)<1e-6)
    }
    // No lamp hangs in the opening.
    const holes=hallHoles(hall)
    for(const [k,d,x,,w] of boxes)if(k==='lamp'&&d>hall.well[0]&&d<hall.well[1])
      assert.ok(holes.every(([l,r])=>x+w/2<l||x-w/2>r),code)
  }
  for(const code of ['S111','S112','S113','S114','S120'])assert.equal(build(code,1).hall,undefined,code)
})
