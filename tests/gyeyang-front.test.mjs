import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gyeyangFront,gyeyangPlot} from '../src/scene/stations/gyeyang-front.ts'
import {gyeyangHall} from '../src/scene/stations/arex-hall-gyeyang.ts'

const labels={exterior:'exterior'}
function draw(line,code,dir,make){
  const {plan,tracks}=departure(db,line,dir===1?0:db[line].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code)
  const b=new Batch(c,{material:()=>({}),has:()=>true,set(){},ownSign(){}}),posts=[],faces=[]
  b.pole=(key,d,x,y,r,h)=>posts.push([b.coord(d,x,y),r,h])
  b.face=(key,d,x,y,w,h,ry)=>faces.push([key,b.coord(d,x,y),b.frame(d).yaw+ry*c.layoutSign(d)])
  make(b,st)
  return {posts,faces}
}
const towers=({posts})=>posts.filter(([,r,h])=>r===2.45&&h>5).map(([p])=>p).sort((a,b)=>a.x-b.x)

test('both lines show the headhouse of Gyeyang at one place, with its name towards the road',()=>{
  const f=1.1,own=draw('Ke','A06',1,(b,st)=>gyeyangHall({b,st,aprons:[],labels,a:0,z:0,f,gap:4.6}))
  const base=towers(own)
  assert.equal(base.length,2)
  for(const dir of [1,-1]){
    const at=draw('Ka','I110',dir,(b,st)=>gyeyangFront(b,st,[],labels,f,4.6,st.d-77,st.d+77)),t=towers(at)
    assert.equal(t.length,2)
    // The two courses are a fraction of a degree out of parallel.
    for(const i of [0,1])assert.ok(t[i].distanceTo(base[i])<.8,dir+' '+t[i].distanceTo(base[i]))
    assert.equal(at.faces.length,1)
    const [,p,yaw]=at.faces[0]
    assert.ok(new Vector3(0,0,1).applyAxisAngle(new Vector3(0,1,0),yaw).z>.99)
    assert.ok(Math.abs(p.x-(base[0].x+base[1].x)/2)<.8&&p.z>base[0].z&&gyeyangPlot(p.x,p.z))
  }
})
