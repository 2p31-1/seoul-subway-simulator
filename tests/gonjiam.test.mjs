import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {noiseRuns} from '../src/seoul/noise.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {platformEnd} from '../src/scene/turnout.ts'
import {gonjiam,gonjiamTop,gonjiamWall,gonjiamWalls} from '../src/scene/stations/gonjiam.ts'

for(const dir of [1,-1])test('the walls and end frames at Gonjiam leave the four tracks free, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Kh',dir===1?0:db.Kh.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='K415')
  const b=new Batch(c,{tile:{},has:()=>true,material:()=>new T.MeshBasicMaterial(),keep:x=>x,set(){}})
  const points=[],local=v=>{
    let d=st.d
    for(let i=0;i<4;i++){const p=c.frame(d);d+=(v.x-p.x)*p.dx+(v.z-p.z)*p.dz}
    const p=c.frame(d)
    return [d,((v.z-p.z)*p.dx-(v.x-p.x)*p.dz)*c.layoutSign(d),v.y-p.y]
  }
  const quad=b.quad.bind(b),rod=b.rod.bind(b),pole=b.pole.bind(b)
  b.quad=(key,...q)=>{for(const v of q.slice(0,4))points.push(local(v));return quad(key,...q)}
  b.rod=(key,p,q,...rest)=>{for(let i=0;i<=20;i++)points.push(local(p.clone().lerp(q,i/20)));return rod(key,p,q,...rest)}
  b.pole=(key,d,x,y,r,h,...rest)=>{for(const k of [-1,1])for(const v of [-.5,0,.5])points.push([d,x+k*r,y+v*h]);return pole(key,d,x,y,r,h,...rest)}
  gonjiamWalls(b,st)
  assert.ok(points.length>500)
  const seen=[Infinity,-Infinity]
  for(const [d,x,y] of points){
    const t=(d-st.d)*dir
    seen[0]=Math.min(seen[0],t);seen[1]=Math.max(seen[1],t)
    if(y<-.3||y>6.5)continue
    const gap=gapAt(c,d),loop=sidingAt(c,d)
    for(const road of [0,gap,loop,gap-loop])assert.ok(Math.abs(x-road)>1.95,`${t.toFixed(1)} ${x.toFixed(2)} ${y.toFixed(2)}`)
  }
  // The longer half points to Pangyo in both directions.
  assert.ok(seen[0]<gonjiam.from&&seen[1]>gonjiam.to&&seen[1]<65)
  assert.ok(Math.abs(gonjiamWall(c,st,-1)+gonjiamWall(c,st,1)-gapAt(c,st.d))<1e-6)
  // The panel wall runs outside the loops and stops before the platforms.
  const panels=noiseRuns(c,{}).filter(r=>r.style==='loopWall')
  assert.equal(panels.length,3)
  for(const r of panels)assert.ok(r.last<=platformEnd(c,st,-1)+2||r.first>=platformEnd(c,st,1)-2,`${r.first-st.d} ${r.last-st.d}`)
})
test('the glass is lowest over the entrance',()=>{
  assert.ok(gonjiamTop(-5)<gonjiamTop(-40)&&gonjiamTop(-5)<gonjiamTop(30))
  assert.ok(gonjiamTop(-60)<=7.6&&gonjiamTop(36)===7.6)
})
