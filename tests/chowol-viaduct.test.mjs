import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {railDecks} from '../src/scene/rail-ground.ts'
import {barriers} from '../src/scene/verge.ts'
import {openFields} from '../src/scene/stations/sindun.ts'
import {towerSites} from '../src/scene/stations/chowol-viaduct.ts'

for(const dir of [1,-1]){
  const {tracks,plan}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  const at=(code,m)=>c.stations.find(s=>s.stop.code===code).d+dir*m
  const deck=d=>railDecks(c).find(p=>d>p.a&&d<p.z)
  test('The line leaves the Chowol cutting for a long viaduct '+dir,()=>{
    for(let m=360;m<2100;m+=60){
      const d=at('K414',m)
      assert.ok(deck(d),m+' m')
      assert.ok(c.frame(d).y-c.surfaceLevel(d)>1.5,m+' m')
    }
    const towers=towerSites(c)
    assert.equal(towers.length,2)
    for(const d of towers)assert.ok(deck(d)&&barriers(c,d-1,d+1).some(r=>r.style==='bridgeWall'))
  })
  test('Gyeonggang gradients stay within three per cent '+dir,()=>{
    for(let d=20;d<c.length-20;d+=20)assert.ok(Math.abs(c.grade(d))<.0301,d+' m '+c.grade(d))
  })
  test('No retaining wall stands beside the paddies past Sindun '+dir,()=>{
    for(const m of [400,900,1600])assert.ok(openFields(c,at('K416',m)))
    assert.ok(!openFields(c,at('K416',1700))&&!openFields(c,at('K416',-100)))
  })
}
