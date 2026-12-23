import test from 'node:test'
import assert from 'node:assert/strict'
import {Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {PlatformBatch} from '../src/scene/platform-access.ts'
import {stationDoors} from '../src/scene/openStation.ts'
import {screenLook} from '../src/scene/stations/incheon-screens.ts'

test('screen prints follow the station on Incheon Lines 1 and 2 and the Seohae Line',()=>{
  const look=(route,code,outside=false)=>screenLook(route,{stop:{code},outside})
  assert.equal(look('Ka','I107'),'green');assert.equal(look('Ka','I120'),'old');assert.equal(look('Ka','I135'),'green')
  assert.equal(look('Kb','I201',true),'two');assert.equal(look('Ki','S19'),'seohae')
  // Korail runs the surface stations and the Ilsan section.
  assert.equal(look('Ki','S11',true),undefined);assert.equal(look('Ki','S08'),undefined)
  assert.equal(look('K7','I120'),undefined)
})

test('strips lie on every leaf, the right one on the right of the reader',()=>{
  for(const [id,code] of [['Ka','I120'],['Kb','I209'],['Ki','S19']])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,id,dir===1?0:db[id].stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code)
    const b=new PlatformBatch(c,{material:()=>({}),has:()=>true,set(){},ownSign(){}})
    const faces=[],bars=[]
    b.face=(...a)=>faces.push(a);b.sweep=()=>{}
    b.box=(key,d,x,y,w,h,l,color)=>{if(key==='paint'&&color===0x9ebec3||color===0xbfe1c8)bars.push(y)}
    const doors=[-7.5,-2.5,2.5,7.5].map(t=>st.d+t),s=st.side,edge=s*st.edge
    stationDoors(b,{},doors,edge,s,1,1.9,0x123456,st.d-12,st.d+12)
    assert.equal(bars.length,0,code)
    const leaves=faces.filter(([k])=>k.includes(' leaf '))
    assert.equal(leaves.length,doors.length*2,code)
    assert.ok(faces.some(([k])=>k.includes(' pane ')),code)
    // Somebody on the platform looks at the track, against the side `s`.
    const o=b.coord(st.d,edge,0),view=b.coord(st.d,edge-s,0).sub(o)
    const right=new Vector3(-view.z,0,view.x)
    for(const [key,d] of leaves){
      const door=doors.reduce((a,v)=>Math.abs(v-d)<Math.abs(a-d)?v:a)
      const to=b.coord(d,edge,0).sub(b.coord(door,edge,0)).dot(right)
      assert.equal(key.endsWith('leaf right'),to>0,`${code} ${dir} ${key}`)
    }
  }
})

test('a few panes of Incheon Line 2 carry the network map',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kb',dir===1?0:db.Kb.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='I209')
    const b=new PlatformBatch(c,{material:()=>({}),has:()=>true,set(){},ownSign(){}}),at=new Set()
    b.box=b.sweep=()=>{};b.face=(key,d)=>{if(key.endsWith(' print'))at.add(Math.round(d-st.d))}
    const doors=Array.from({length:7},(_,i)=>st.d-15+5*i)
    stationDoors(b,{},doors,st.side*st.edge,st.side,1,1.9,0x123456,st.d-23,st.d+23)
    assert.ok(at.size>=1&&at.size<=3,[...at].join())
  }
})
