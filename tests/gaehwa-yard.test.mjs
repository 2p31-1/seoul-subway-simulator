import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,gimpoLead,trackSection} from '../src/scene/way.ts'
import {gaehwa} from '../src/scene/gaehwa.ts'

const kit={has:key=>key!=='Seoul foliage',material:key=>({name:key}),ownSign:()=>{}}
function approach(dir){
  const {plan,tracks}=departure(db,'K9',dir===1?0:db.K9.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  return {c,st:c.stations.find(s=>s.stop.code==='901')}
}
// Convert the actual rendered centres back to the yard survey axes.
const dx=-Math.sin(1.91694508),dz=-Math.cos(1.91694508)
function local(x,z){
  x+=16016
  z+=1380.1
  return [x*dx+z*dz,z*dx-x*dz]
}
const close=(a,b)=>Math.abs(a-b)<.001
test('The depot lead connects the depot-side road to OSM 420058750 in both directions',t=>{
  const original=Batch.prototype.sweep
  const leads=[],posts=[]
  t.mock.method(Batch.prototype,'box',function(key,d,x,y,w,h){
    if(y+h/2>.5&&y-h/2<4.1)posts.push({d,x,w,key})
  })
  t.mock.method(Batch.prototype,'sweep',function(key,a,z,profile,color,tile,step,shift,...rest){
    if(key==='chrome'&&profile.length===4)leads.push({a,z,shift,profile})
    return original.call(this,key,a,z,profile,color,tile,step,shift,...rest)
  })
  for(const dir of [1,-1]){
    const {c,st}=approach(dir)
    const at=offset=>st.d+dir*offset
    leads.length=posts.length=0
    // Place the streaming boundary inside the turnout and extend the far
    // section beyond the point where the concrete parapet resumes.
    for(const [a,z] of [[320,351],[351,470]]){
      trackSection(c,kit,Math.min(at(a),at(z)),Math.max(at(a),at(z)))
    }
    assert.equal(leads.length,4)
    const [first,second,last]=leads
    const start=dir>0?first.a:first.z,end=dir>0?last.z:last.a
    assert.equal(first.shift(start),dir>0?0:gapAt(c,start))
    assert.ok(close(first.shift(at(351)),last.shift(at(351))))
    assert.ok(close(second.profile[0][0]-first.profile.at(-1)[0],1.435))
    const batch=new Batch(c,kit)
    const p=batch.coord(end,last.shift(end),0)
    const [u,q]=local(p.x,p.z)
    assert.ok(Math.hypot(u-374.1,q-3.1)<.03,`dir ${dir} joins at ${u},${q}`)
    const offsets=[]
    for(const [a,z] of [[start,at(351)],[at(351),end]]){
      const axis=a===start?first.shift:last.shift
      for(let i=0;i<=20;i++){
        const d=a+(z-a)*i/20
        offsets.push(((dir>0?0:gapAt(c,d))-axis(d))*dir)
      }
    }
    assert.deepEqual(offsets,[...offsets].sort((a,b)=>a-b))
    const beside=posts.filter(({d})=>(d-start)*dir>=0&&(end-d)*dir>=0)
    assert.ok(beside.some(({key})=>key==='cement'))
    for(const {d,x,w,key} of beside){
      const axis=(d-at(351))*dir<0?first.shift:last.shift
      assert.ok(Math.abs(x-axis(d))-w/2>c.line.train.width/2,`${key} blocks the lead at ${d}`)
    }
  }
})

test('All eight stabling tracks and the inspection hall are connected to the headshunt',()=>{
  const {c,st}=approach(1)
  const b=new Batch(c,kit),edges=[],stops=[],pads=[],cars=[]
  b.sweep=()=>{}
  b.add=(_,key,{elements:m})=>{
    const width=Math.hypot(m[0],m[1],m[2]),length=Math.hypot(m[8],m[9],m[10])
    const center=local(m[12],m[14])
    if(key==='depot ballast'&&close(width,3.12)){
      edges.push([-.5,.5].map(k=>local(m[12]+m[8]*k,m[14]+m[10]*k)))
    }
    if(key==='steel'&&close(width,1.86)&&close(length,.43))stops.push(center)
    if(key==='rubber'&&close(width,.35)&&close(length,.16))pads.push(center)
    if(key==='base'&&close(width,3.09)&&close(length,19.58))cars.push(center)
  }
  gaehwa(b,st,gapAt(c,st.d),c.line.train.floor-.026,{nameFor:()=>''},()=>{})
  const id=([u,q])=>u.toFixed(1)+','+q.toFixed(1)
  const reached=new Set(['374.1,3.1'])
  for(let previous=0;previous!==reached.size;){
    previous=reached.size
    for(const [a,z] of edges){
      if(reached.has(id(a)))reached.add(id(z))
      if(reached.has(id(z)))reached.add(id(a))
    }
  }
  assert.equal(stops.length,9)
  for(const stop of stops){
    assert.ok(reached.has(id(stop)),id(stop))
    const [u,q]=stop,sign=u>1000?-1:1
    const facing=pads.filter(([t,x])=>Math.abs(q-x)<1&&Math.abs(t-u)<1&&sign*(t-u)>0)
    assert.equal(facing.length,2,id(stop))
  }
  assert.equal([...reached].filter(p=>p.startsWith('140.0,')).length,11)
  assert.equal(cars.length,12)
  for(const [t,x] of cars){
    const overRails=edges.some(([[a,q],[z,w]])=>a<=t&&t<=z&&Math.abs(q+(w-q)*(t-a)/(z-a)-x)<.4)
    assert.ok(overRails,`car off track at ${t},${x}`)
  }
})

for(const dir of [1,-1])test('Gaehwa depot slab clears both running roads and the lead joins in elevation '+dir,()=>{
  const {c,st}=approach(dir)
  const b=new Batch(c,kit),pads=[],ends=[],lead=[]
  b.sweep=()=>{}
  b.add=(_,key,m)=>{
    const e=m.elements,w=Math.hypot(e[0],e[1],e[2])
    if(w>4&&e[5]>.3&&['depot ballast','depot grass','base'].includes(key))pads.push(m.clone().invert())
    if(!(key==='depot ballast'&&close(w,3.12)||key==='steel'&&close(w,.032)))return
    const p=new Vector3(0,0,-.5).applyMatrix4(m)
    const [t,q]=local(p.x,p.z)
    if(key==='depot ballast'&&t>=374&&t<483&&q<3.2+(t-374)*.4)lead.push(m.clone())
    if(Math.hypot(t-374.1,q-3.1)<.02)ends.push(p.y+(key==='depot ballast'?.479:0))
  }
  gaehwa(b,st,gapAt(c,st.d),c.line.train.floor-.026,{nameFor:()=>''},()=>{})
  const entry=st.d+dir*gimpoLead(dir).end,y=c.frame(entry).y
  assert.equal(ends.length,3)
  for(const height of [0,4.6,5.58])assert.ok(ends.some(v=>close(v,y+height)))
  assert.ok(pads.length>0)
  assert.ok(lead.length>=5)
  for(const m of lead)for(let i=-10;i<=10;i++){
    const p=new Vector3(0,1,i/20).applyMatrix4(m)
    for(const inverse of pads){
      const q=p.clone().applyMatrix4(inverse)
      if(Math.abs(q.x)<.5&&Math.abs(q.z)<.5)assert.ok(q.y>.5,'yard covers lead at '+local(p.x,p.z))
    }
  }
  for(let t=100;t<=720;t+=2){
    const d=st.d+t*dir
    for(const x of [0,gapAt(c,d)])for(const offset of [-.75,.75]){
      const p=b.coord(d,x+offset,-.17)
      for(const inverse of pads){
        const q=p.clone().applyMatrix4(inverse)
        if(Math.abs(q.x)<.5&&Math.abs(q.z)<.5)assert.ok(q.y>.5,'yard covers rail at '+t)
      }
    }
  }
})
