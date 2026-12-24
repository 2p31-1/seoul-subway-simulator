import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {cutTop,sindun,sindunHall,sindunRoof,sindunStation,walledCut} from '../src/scene/stations/sindun.ts'
import {gapAt} from '../src/scene/way.ts'
import {platformEnd} from '../src/scene/turnout.ts'

for(const dir of [1,-1])test(`Sindundoyechon lies in a walled cutting with its hall over the wire, direction ${dir}`,()=>{
  const {plan,tracks}=departure(db,'Kh',dir===1?0:db.Kh.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>sindun(c,s)),rail=c.frame(st.d).y
  // The street is about one storey above the rail.
  assert.ok(st.ground-rail>3.5&&st.ground-rail<5)
  assert.ok(Math.abs(cutTop(0)-(st.ground-rail))<1)
  assert.deepEqual(walledCut(c,st.d),[34,84])
  assert.equal(walledCut(c,st.d+dir*600),undefined)
  // The canopies stop on both sides of the hall.
  const from=platformEnd(c,st,-1),to=platformEnd(c,st,1),roofs=sindunRoof(c,st,from,to)
  assert.equal(roofs[0][0],from);assert.equal(roofs[1][1],to)
  for(const [a,z] of roofs){
    assert.ok(z-a>30)
    for(let d=a+.5;d<z-.5;d++)assert.ok(!sindunHall(c,st,d))
  }
  assert.equal(Math.round(roofs[1][0]-roofs[0][1]),30)
  const gap=gapAt(c,st.d),e=st.edge,f=c.line.train.floor-.026
  const aprons=[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}}),boxes=[],faces=[]
  b.add=(shape,key,m)=>assert.ok(m.elements.every(Number.isFinite),key)
  b.box=(...a)=>boxes.push(a);b.face=(...a)=>faces.push(a)
  sindunStation(b,st,aprons,{exit:'exit',exterior:'exterior'},platformEnd(c,st,-1),platformEnd(c,st,1),f)
  for(const [key,d,x,y,w,h] of boxes)for(const axis of [0,gap]){
    if(Math.abs(axis-x)-w/2>=c.line.train.width/2+.35)continue
    // Over a track only the hall is left, above the wire and its hangers.
    assert.ok(y-h/2>6.25||y+h/2<0,`${key} ${x} ${y} at ${d-st.d}`)
  }
  const steps=boxes.filter(([key,,,y,w])=>key==='cement'&&w===1.1).map(([,d,,y,,h])=>[(d-st.d)*dir,y+h/2]).sort((p,q)=>p[0]-q[0])
  assert.ok(steps.length===80)
  for(let i=1;i<steps.length;i++)assert.ok(steps[i][1]>=steps[i-1][1])
  assert.ok(steps.at(-1)[1]>7.5)
  assert.equal(faces.filter(([key])=>key==='exterior').length,2)
})
