import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {MeshBasicMaterial} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {departures} from '../src/seoul/service.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K9-0.bin',import.meta.url))))
const near=(a,b,tolerance=.0001)=>assert.ok(Math.abs(a-b)<tolerance,`${a} vs ${b}`)
const material=new MeshBasicMaterial()

function load(key,dir,timed=false){
  const i=key==='K9'?6:5
  const booking=timed?departures(runs,key,i,dir,0).find(b=>b.run[4][b.at][3]):undefined
  const {plan,tracks}=departure(db,key,i,dir,booking)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.code==='907')
  const model=new Station(c,{material:()=>material,remove(){}},st,{},null,{})
  return {c,st,model}
}

for(const dir of [1,-1])for(const key of ['K9','K9X']){
  test(`Gayang ${key} ${dir} keeps four roads clear of the stairs and screen doors`,()=>{
    const {c,st,model}=load(key,dir)
    const doors=[],objects=[],headers=[],stairs=[]
    const mid=gapAt(c,st.d)/2
    near(st.half,82.5)
    assert.equal(c.doorSide(st),key==='K9'?-1:1)
    for(const b of [model.batch,model.slideA,model.slideB,model.steps]){
      b.add=()=>{}
      b.box=(mat,d,x,y,w,h,len,color,yaw=0)=>{
        if(mat==='glass'&&b===model.slideA)doors.push({d,x})
        if(mat==='granite'&&w>1.5&&len<.3)stairs.push({d,x})
        if(y+h/2>.2&&y-h/2<4.2&&d>=model.a&&d<=model.z)
          objects.push({d,x,w:Math.abs(w*Math.cos(yaw))+Math.abs(len*Math.sin(yaw)),mat})
      }
      b.face=(mat,d,x,y,w,h)=>{
        if(w===2.48&&h===.413)headers.push({mat,d,x})
      }
    }
    model.platform()
    model.platformDoors()
    model.furniture()
    model.canopy()
    assert.equal(model.aprons.length,2)
    for(const {left,right,fence} of model.aprons){
      assert.equal(fence,0)
      near(right-left,9.45-2*st.edge)
      assert.ok(stairs.some(p=>p.x>left&&p.x<right&&Math.abs(p.d-st.d-dir*24)<1))
    }
    const active=key==='K9'?model.aprons[0].left:model.aprons[0].right
    // Only the 24 gates beside the six cars belong to the moving leaves.
    assert.equal(doors.length,24)
    for(const {d} of doors)assert.ok(Math.abs(d-st.d)<60)
    for(const {x} of doors)near(x,active+st.side*.232)
    for(const name of ['nineLocalHeader','nineFarLocalHeader','nineExpressHeader','nineFarExpressHeader'])
      assert.equal(headers.filter(h=>h.mat===model.labels[name]).length,32,name)
    for(const d of [st.d-82.5,st.d,st.d+82.5]){
      const gap=gapAt(c,d),sid=sidingAt(c,d)
      near(gap/2,mid)
      const roads=[0,gap,sid,gap-sid].sort((a,b)=>a-b)
      for(const [i,x] of [-11.75,-2.3,2.3,11.75].entries())near(roads[i]-mid,x)
      for(const q of objects)for(const rail of roads)assert.ok(Math.abs(q.x-rail)-q.w*.5>=1.55,JSON.stringify({q,rail}))
    }
    for(const s of [-1,1]){
      let prev=9.45
      for(let d=82.5;d<249;d+=.5){
        const spread=Math.abs(sidingAt(c,st.d+s*d))
        assert.ok(prev-spread>=-.0001&&prev-spread<.1)
        prev=spread
      }
      near(prev,0)
    }
    model.dispose()
  })
}

for(const dir of [1,-1])test(`Gayang overtake ${dir} moves only the adjacent express doors on its own clock`,()=>{
  const {c,st,model}=load('K9',dir,true)
  const service=c.track.service
  const row=service.times[st.i],arrival=row[3]-service.start,departure=row[5]-service.start
  model.platform()
  model.platformDoors()
  const leaves=model.batch.group.children.filter(g=>g.name.startsWith('Gayang express'))
  assert.equal(leaves.length,2)
  const meshes=leaves.flatMap(g=>g.children)
  const read=mesh=>mesh.instanceMatrix.array.slice(12,15)
  const before=meshes.map(read)
  for(const [t,door] of [[arrival-1,0],[arrival,0],[arrival+1,.5],[arrival+2,1],
    [departure-2,1],[departure-1,.5],[departure,0],[departure+2,0]]){
    model.update(1,t)
    for(const [i,mesh] of meshes.entries()){
      const [x,,z]=read(mesh)
      near(Math.hypot(x-before[i][0],z-before[i][2]),door*.93,.003)
    }
  }
  model.dispose()
  for(const g of leaves)assert.equal(g.children.length,0)
})
