import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {gapAt,isTube,sidingAt} from '../src/scene/way.ts'
import {stationDoors} from '../src/scene/openStation.ts'
import {seoulTunnel} from '../src/scene/seoul-tunnel.ts'

function run(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:10,dir)
  return new Course(plan.line,dir,tracks)
}

test('Gimpo has single rectangular approaches, with no second road running into the end wall',()=>{
  for(const key of ['K9','K9X','Ke'])for(const dir of [1,-1]){
    const course=run(key,dir)
    const station=course.stations.find(s=>s.stop.name==='김포공항')
    assert.equal(station.half,82.5)
    for(const delta of [-335,-101,101,335]){
      const p=station.d+delta
      assert.equal(isTube(course,p),true)
      const sections=[]
      seoulTunnel({course,box(){},sweep:(...args)=>sections.push(args)},p-.4,p+.4,true)
      const [material,,,profile,,,,centre]=sections[0]
      assert.equal(material,'cement')
      assert.equal(profile.length,8)
      assert.equal(centre(p),0)
      assert.equal(Math.abs(sidingAt(course,p)),0)
    }
    for(const delta of [-365,365])assert.equal(isTube(course,station.d+delta),false)
  }
})

test('Magongnaru and Dongjak identify all four platform faces for either train',()=>{
  const labels={nineLocalHeader:'near local',nineExpressHeader:'near express',
    nineFarLocalHeader:'far local',nineFarExpressHeader:'far express'}
  for(const key of ['K9','K9X'])for(const dir of [1,-1]){
    const course=run(key,dir)
    for(const station of course.stations.filter(s=>['905','920'].includes(s.stop.code))){
      const {d,edge}=station
      const gap=gapAt(course,d),adjacent=sidingAt(course,d)
      const outer=Math.min(0,adjacent),inner=Math.max(0,adjacent)
      const actual=[]
      const b={course,sweep(){},box(){},face(key){if(key)actual.push(key)}}
      for(const [x,side] of [[outer+edge,1],[inner-edge,-1],[gap-inner+edge,1],[gap-outer-edge,-1]]){
        stationDoors(b,labels,[d],x,side,1.12,1.4,0,d-2,d+2)
      }
      assert.deepEqual(actual,['near local','near express','far express','far local'])
    }
  }
})
