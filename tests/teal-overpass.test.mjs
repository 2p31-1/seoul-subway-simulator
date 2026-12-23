import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Clearance} from '../src/scene/clearance.ts'
import {roadGrade} from '../src/scene/road-grade.ts'
import {surveyRoads} from '../src/scene/road-survey.ts'
import {tealDepth,tealGirders,tealSpan} from '../src/scene/teal-overpass.ts'

const [roads]=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-streets.bin',import.meta.url))))
const near=Object.values(roads).flat().filter(r=>tealSpan(r)&&Math.hypot((r[0]+r[2])/2+13930,(r[1]+r[3])/2+7420)<330)

test('the ring road beside Daegok gets four lanes per deck once',()=>{
  assert.ok(near.length>20)
  const wide=surveyRoads(near)
  for(const r of wide)assert.deepEqual([r[4],r[6]],[13.6,4])
  assert.strictEqual(surveyRoads(wide),wide)
})

for(const dir of [1,-1])test('teal girders and piers stay out of the line 3 envelope, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'K3',dir===1?0:db.K3.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),clearance=new Clearance(c)
  const land={ground:()=>8,onTrack:()=>false},cells=Object.fromEntries(Object.entries(roads).filter(([k])=>{
    const [i,j]=k.split(',').map(Number);return Math.abs(i+56)<6&&Math.abs(j+30)<6}))
  const grade=roadGrade(c,land,clearance,cells),rows=surveyRoads(near)
  let crossing=0,piers=0
  for(const r of rows){
    const p=grade.profile(r),length=Math.hypot(r[2]-r[0],r[3]-r[1])
    if(p.roof!==-Infinity){
      crossing++
      assert.ok(Math.min(p.a,p.b)>=p.roof+tealDepth-.01)
    }
    let low=0,here=0
    const spot=(x,y,z,w,h)=>{here++;assert.equal(clearance.floor(x,z,2.6,2.6,0),-Infinity);assert.ok(h>0)}
    tealGirders({block:(k,x,y,z,w,h)=>spot(x,y,z,w,h),solid:(g,k,x,y,z,w,h)=>spot(x,y,z,w,h)},r,p.a,p.b,.3,
      (q,y,w,d)=>{low=Math.min(low,y-d/2)},land,clearance)
    assert.ok(low>-tealDepth)
    if(here)piers++
    assert.ok(length<60)
  }
  assert.ok(crossing>=2,'crossing '+crossing)
  assert.ok(piers>=near.length*.5,'piers '+piers)
})
