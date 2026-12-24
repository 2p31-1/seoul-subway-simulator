import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {suinRoof} from '../src/scene/stations/suin.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const labels={nameFor:()=>'name',ads:['ad','ad','ad','ad'],exit:'exit',led:'led',platform:'platform',pole:'pole',exterior:'exterior'}
for(const dir of [1,-1])test(`Suin halls keep the trains and the wire clear, direction ${dir}`,()=>{
  const {plan,tracks}=departure(db,'Kd',dir===1?0:db.Kd.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),seen=[]
  for(const st of c.stations){
    const e=st.edge,far=gapAt(c,st.d),gap=st.siding==='outer'?sidingAt(c,st.d):far
    const inner=st.siding==='inner'?sidingAt(c,st.d):0
    const aprons=inner?[{left:inner+e,right:-e,fence:0},{left:far+e,right:far-inner-e,fence:0}]:st.layout==='island'?[{left:e,right:gap-e,fence:0},{left:far-gap+e,right:far-e,fence:0}]
      :[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
    const outside=Math.min(0,sidingAt(c,st.d))
    const lo=Math.min(...aprons.map(p=>p.left),outside-2.36),hi=Math.max(...aprons.map(p=>p.right),far-outside+2.36)
    const roof=suinRoof(c,st,lo,hi)
    if(!roof)continue
    seen.push(st.stop.name)
    const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}}),calls={box:[],pole:[],sweep:[],rod:[],face:[],quad:[]}
    for(const [method,list] of Object.entries(calls))b[method]=(...args)=>list.push(args)
    const f=c.line.train.floor-.026
    openStation(b,st,aprons,labels,f,gap,()=>{})
    const siding=sidingAt(c,st.d)
    // The shared platform edge stands 1.65 m from the track centre.
    const roads=[0,far,...(siding?[siding,far-siding]:[])],half=c.line.train.width/2+.05
    for(const axis of roads){
      // The roof stays above the pantograph and its insulators.
      assert.ok(roof.at(axis)-.7>5.6,`${st.stop.name} roof ${roof.at(axis)} at ${axis}`)
      for(const [key,d,x,y,w,h] of calls.box)
        if(y+h/2>.3&&y-h/2<4.4)assert.ok(Math.abs(x-axis)-w/2>half,`${st.stop.name} ${key} box ${x},${y} w ${w} at ${d-st.d} road ${axis} half ${half}`)
      for(const [key,d,x,y,r,h] of calls.pole)
        if(y+h/2>.3&&y-h/2<4.4)assert.ok(Math.abs(x-axis)-r>half,`${st.stop.name} ${key} pole ${x},${y} ${d-st.d}`)
    }
    // One continuous light over the middle, except under the plain Eocheon roof.
    assert.equal(calls.sweep.filter(([key,,,points,color])=>key==='glass'&&points.length===3&&color===0xe6eff0).length,st.stop.name==='어천'?0:1)
  }
  assert.deepEqual(seen.sort(),['죽전','소래포구','어천','월곶','원인재','인천논현','호구포'].sort())
})
test('dark slabs at Wangsimni and Soraepogu stay off the door pads, the edges and the stairs',async()=>{
  const {darkSlabs}=await import('../src/scene/stations/dark-slabs.ts')
  const rows=[]
  const b={course:{line:{code:'Kd'}},box:(...p)=>rows.push(p)},st={d:100,stop:{code:'K261'}}
  darkSlabs(b,st,[{left:-7.4,right:-1.6,fence:-1},{left:5.8,right:11.6,fence:1}],35,165,1.1,0,4.8)
  assert.ok(rows.length>60)
  for(const [,d,x] of rows){
    assert.ok(Math.abs(d-100)>12)
    const u=x<0?-1.6-x:x-5.8
    assert.ok(u>1.7&&u<5.5)
  }
})
