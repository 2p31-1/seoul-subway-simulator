import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {airportLight} from '../src/scene/airport-stations.ts'
import {openStation} from '../src/scene/openStation.ts'
import {gapAt} from '../src/scene/way.ts'

for(const dir of [-1,1])test('AREX underground terminal islands and overhead brackets, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Ke',dir>0?12:13,dir)
  const course=new Course(plan.line,dir,tracks)
  for(const code of ['A10','A11']){
    const st=course.stations.find(s=>s.stop.code===code)
    assert.equal(st.outside,false)
    assert.equal(st.layout,'island')
    assert.equal(st.side,1)
    const gap=gapAt(course,st.d)
    const apron={left:st.edge,right:gap-st.edge,fence:0}
    assert.ok(apron.right-apron.left>=8.9)
    const boxes=[],poles=[],faces=[],materials=new Map()
    const kit={has:key=>materials.has(key),set:(key,mat)=>materials.set(key,mat),material:key=>materials.get(key)}
    const b={course,kit,box:(...args)=>boxes.push(args),pole:(...args)=>poles.push(args),
      face:key=>faces.push(key),coord:(...args)=>args,rod(){},sweep(){}}
    const labels={nameFor:()=>code,exit:'exit',map:'map',platform:'platform',led:'led'}
    openStation(b,st,[apron],labels,plan.line.train.floor-.026,gap,()=>{})
    for(const sign of [code,'exit','map','platform','led'])assert.ok(faces.includes(sign))
    assert.equal(poles.some(([key])=>key==='lamp'),code==='A10')
    assert.equal(boxes.some(([key])=>key==='arex-skylight'),code==='A10')
    for(const track of [0,gap]){
      const aboveTrack=boxes.filter(([,,x,,width])=>Math.abs(x-track)<width/2+plan.line.train.width/2)
      for(const [key,,,y,,h] of aboveTrack)assert.ok(y-h/2>plan.line.train.wire,code+' '+key)
      const beams=aboveTrack.filter(([,,,y,,h])=>Math.abs(y-h/2-6.4)<.001)
      assert.deepEqual(beams.map(([,d])=>Math.round(d-st.d)),Array.from({length:13},(_,i)=>10*(i-6)))
    }
    const colors=new Set()
    for(const mode of ['day','dusk','night']){
      airportLight(kit,mode)
      colors.add(kit.material('arex-skylight')?.color.getHex())
    }
    assert.equal(colors.size,code==='A10'?3:1)
  }
})
