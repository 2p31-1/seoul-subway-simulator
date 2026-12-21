import {test} from 'node:test'
import assert from 'node:assert/strict'
import {scenery} from '../scripts/seoul/audit-sidetracks.mjs'
import {vergeLand} from '../src/scene/verge.ts'
import {roadAxes} from '../src/scene/wayside.ts'
import {joinAxes,joinOffset,joinOpenings,joinsBetween} from '../src/scene/yard-joins.ts'

test('mapped sidings run into the formation where walls make room for them',()=>{
  const land=scenery('Kf',1),c=land.c
  // Nothing is joined before the map is there.
  assert.deepEqual(joinsBetween(c,0,c.length),[])
  vergeLand.set(c,land)
  const joins=[]
  for(let d=0;d<c.length;d+=600)for(const j of joinsBetween(c,d,d+600))if(!joins.includes(j))joins.push(j)
  assert.ok(joins.length>10)
  assert.ok(joins.some(j=>j.merges)&&joins.some(j=>j.points[0][1]<0)&&joins.some(j=>j.points[0][1]>0))
  for(const join of joins){
    const {points,side,merges}=join,road=d=>side*Math.max(...roadAxes(c,d,false).map(r=>r*side)),[from]=points[0],[to]=points.at(-1)
    assert.ok(to>from&&to-from<450)
    let previous=joinOffset(join,from)
    for(let d=from;d<=to;d+=1){
      const x=joinOffset(join,d)
      assert.ok(Math.abs(x-previous)<.6,'smooth at '+d)
      assert.ok((x-road(d))*side>-1,'outside at '+d)
      previous=x
    }
    if(merges)assert.ok([points[0],points.at(-1)].some(([d,x])=>roadAxes(c,d,false).some(r=>Math.abs(r-x)<1e-9)))
    const mid=(from+to)/2
    assert.ok(joinOpenings(c,mid,mid+1,side).length)
    if(Math.abs(joinOffset(join,mid)-road(mid))>.1)assert.ok(joinAxes(c,mid).some(x=>Math.abs(x-joinOffset(join,mid))<1e-9))
    // Every section finds the same join, whichever one asks.
    assert.ok(joinsBetween(c,mid,mid+60).some(o=>Math.abs(o.points[0][0]-from)<.01))
  }
})
