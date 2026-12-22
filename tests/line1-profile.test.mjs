import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {levels} from '../src/seoul/line1-profile.ts'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8'))
function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}

test('surface sections of Line 1 follow the ground at the same height both ways',()=>{
  const seen=new Map()
  for(const key of ['K1','K1S','K1D'])for(const dir of [1,-1]){
    const c=course(key,dir)
    let fitted=0
    for(const s of c.stations){
      const row=levels[s.stop.code]
      if(!row)continue
      fitted++
      const y=c.frame(s.d).y
      assert.ok(Math.abs(y-row[2])<.02,`${key} ${dir} ${s.stop.name} ${y}`)
      assert.ok(Math.abs(c.surfaceLevel(s.d)-row[1])<.02,s.stop.name)
      for(const end of [-1,1])assert.ok(Math.abs(c.frame(s.d+end*c.halfTrain).y-y)<.02,s.stop.name)
      seen.set(s.stop.code,y)
    }
    assert.ok(fitted>10)
    let peak=0
    for(let d=0;d<c.length;d+=5)peak=Math.max(peak,Math.abs(c.grade(d)))
    assert.ok(peak<=.03,String(peak))
  }
  const shared=course('K4',1).stations.find(s=>s.stop.name==='금정')
  assert.ok(Math.abs(course('K4',1).frame(shared.d).y-seen.get('P149'))<.02)
})
