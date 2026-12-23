import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {incheon1Underground} from '../src/scene/stations/incheon1-underground.ts'
import {incheon2Underground} from '../src/scene/stations/incheon2-underground.ts'
import {seohaeUnderground} from '../src/scene/stations/seohae-underground.ts'

const fitted={Ka:incheon1Underground,Kb:incheon2Underground,Ki:seohaeUnderground}
test('nothing covers the lit shafts over the stairs of the fitted stations',()=>{
  let shafts=0
  for(const [route,own] of Object.entries(fitted))for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks)
    for(const st of c.stations.filter(st=>own(c,st))){
      const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
      const model=new Station(c,kit,st,{},null,{}),b=model.batch,flat=[]
      b.add=()=>{};b.quad=()=>{}
      b.sweep=(key,a,z,p)=>{if(p.length===2&&Math.abs(p[0][1]-p[1][1])<1e-6&&p[0][1]>model.floor+3.8)flat.push({key,a,z,l:Math.min(p[0][0],p[1][0]),r:Math.max(p[0][0],p[1][0]),h:p[0][1]})}
      model.platform();model.furniture();model.canopy()
      const tops=flat.filter(s=>s.key==='light'&&s.h>model.y+2),lids=flat.filter(s=>s.key==='cement')
      // The ticket hall lines one of the two shafts of each platform itself.
      assert.ok(tops.length>=(model.hall?route==='Kb'?0:model.hall.flights.length:2),st.stop.code+' has '+tops.length+' shafts');assert.ok(lids.length>=3)
      if(model.hall)assert.ok(flat.every(s=>s.z<=model.hall.a||s.a>=model.hall.z||s.key==='granite'||s.h<model.hall.y-.02),st.stop.code+' reaches into its hall')
      shafts+=tops.length
      for(const t of tops)for(const s of lids){
        if(s.h>=t.h)continue
        assert.ok(s.z<=t.a+.01||s.a>=t.z-.01||s.r<=t.l+.05||s.l>=t.r-.05,st.stop.code+' '+dir+' is covered')
      }
    }
  }
  assert.ok(shafts>80)
})
