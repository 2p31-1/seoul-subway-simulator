import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gimpoLayout,gimpoTransfer} from '../src/scene/gimpo-transfer.ts'

function road(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:10,dir)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.name==='김포공항')
  return {c,st,layout:gimpoLayout(st,dir)}
}

test('AREX non-stop services pass the same two closed banks of 32 doorways',()=>{
  const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/Ke-0.bin',import.meta.url))))
  for(const dir of [1,-1]){
    const run=runs.find(r=>r[1]==='직통'&&r[3]===dir)
    const {plan,tracks}=departure(db,'Ke',run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='A05')
    assert.equal(c.line.train.code,'KeX')
    const b=new Batch(c,{has:()=>true,ownSign:()=>{}})
    let panels=0
    b.box=(key,d,x,y,w)=>{if(key==='glass'&&w===.028)panels++}
    b.add=()=>{}
    const inactive={box:()=>assert.fail('Unexpected animated screen door')}
    gimpoTransfer(b,st,{ads:[],nameFor:()=>''},1.124,[inactive,inactive],inactive)
    assert.equal(panels,128)
  }
})

for(const key of ['K9','K9X','Ke']){
  test(key+' has opposite door sides across the two Gimpo transfer levels',()=>{
    const heights=[]
    for(const dir of [1,-1]){
      const {c,st,layout}=road(key,dir)
      const upper=key==='Ke'?dir<0:dir>0
      assert.equal(layout.upper,upper)
      assert.equal(st.layout,'stacked')
      assert.equal(c.doorSide(st),dir)
      assert.equal(layout.siding!==undefined,upper)
      const b=new Batch(c,{})
      const nine=b.coord(st.d,layout.nineTrack,0),airport=b.coord(st.d,layout.airportTrack,0)
      assert.ok(airport.z-nine.z>20)
      if(upper)assert.ok(nine.z-b.coord(st.d,layout.siding,0).z>11)
      heights[upper?1:0]=nine.y
    }
    assert.ok(Math.abs(heights[1]-heights[0]-6.9)<.01)
  })
  for(const dir of [1,-1])test(key+' direction '+dir+' animates only the occupied Gimpo doors',()=>{
    const {c,st,layout}=road(key,dir)
    const signs=[]
    const b=new Batch(c,{has:()=>true,ownSign:key=>signs.push(key)})
    const doors=[[],[]],closed=[],rails=[]
    const noop=()=>{}
    const leaves=doors.map(row=>({box:(key,d,x)=>{if(key==='glass')row.push([d,x])},face:noop}))
    b.sweep=(key,a,z,points)=>{
      if(key==='chrome')rails.push(points[1][0])
      assert.ok(points.every(p=>p.every(Number.isFinite)))
    }
    b.add=(shape,key,matrix)=>assert.ok(matrix.elements.every(Number.isFinite),key)
    const box=b.box.bind(b)
    b.box=(key,d,x,h,w,y,l,...rest)=>{
      if(key==='glass'&&w===.028)closed.push([d,x])
      box(key,d,x,h,w,y,l,...rest)
    }
    const nameFor=other=>{assert.equal(other,false);return 'name'}
    gimpoTransfer(b,st,{ads:[],nameFor,operator:''},c.line.train.floor-.026,leaves,{box:noop})
    const level=layout.upper?'B3':'B4'
    assert.deepEqual(signs,['gimpo-'+level+'-9','gimpo-pillar-'+level+'-9',
      'gimpo-'+level+'-AREX','gimpo-pillar-'+level+'-AREX'])
    assert.equal(rails.length,layout.upper?4:2)
    assert.ok(rails.every(x=>Math.abs(x)>10))
    assert.equal(doors[0].length,24)
    assert.equal(doors[1].length,24)
    const expected=[]
    for(let i=0;i<6;i++)for(const dz of c.line.train.doors)expected.push(st.d+50-i*20-dz)
    expected.sort((a,b)=>a-b)
    for(const [i,[d,x]] of doors[0].entries()){
      assert.ok(Math.abs((d+doors[1][i][0])/2-expected[i])<1e-5)
      assert.ok(x*st.side>1.65&&x*st.side<2.2)
    }
    assert.equal(closed.filter(([,x])=>Math.abs(x)>10).length,64)
    assert.equal(closed.filter(([,x])=>Math.abs(x)<10).length,16)
  })
}
