import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {stationHouses} from '../src/scene/stations/houses.ts'
import {viaductHouse,viaductStorey} from '../src/scene/stations/viaduct-house.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
// Terrain keeps its rasters on the instance, as SeoulLand does.
class Land{
  level=12
  ground(){return this.level}
}
const labels={korail:true,ads:[],nameFor:()=>'',exterior:'exterior'}

test('Station houses, forecourts and viaduct storeys read the terrain they stand on',()=>{
  for(const key of ['Kf','Kc'])for(const dir of [1,-1]){
    const c=course(key,dir)
    vergeLand.set(c,new Land())
    let paved=0,storeys=0
    for(const st of c.stations){
      const b=new Batch(c,{})
      b.add=()=>{}
      b.quad=(material,...corners)=>{
        if(material!=='paving-open')return
        for(const p of corners.slice(0,4))assert.ok(Math.abs(p.y-12.09)<1e-6)
        paved++
      }
      stationHouses(b,st,labels)
      if(!viaductHouse(key,st.stop.code))continue
      viaductStorey(b,st,-6,10,st.d-90,st.d+90,1.1,labels)
      storeys++
    }
    assert.ok(paved>50,`${key} ${dir}: ${paved} paving squares`)
    assert.equal(storeys,key==='Kf'?2:0)
  }
})
