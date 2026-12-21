import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Matrix4,MeshBasicMaterial,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {gapAt,sidingAt,trackSection} from '../src/scene/way.ts'
import {overhead} from '../src/scene/catenary.ts'
import {jungangViaduct} from '../src/scene/jungang.ts'
import {platformEnd,switchGeometry,turnoutEnd} from '../src/scene/turnout.ts'

const kit={has:()=>true,ownSign(){},material:name=>Object.assign(new MeshBasicMaterial(),{name})}
const runs=key=>JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/'+key+'-0.bin',import.meta.url))))
function route(key,dir,run){
  const booking=run&&{run,at:0,runs:[],day:0}
  const {plan,tracks}=departure(db,key,run?.[4][0][0]??0,dir,booking)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.code==='K119')
  return {c,st,at:offset=>st.d+dir*offset}
}

for(const dir of [1,-1]){
  const routes=['Kc','Kf'].map(key=>route(key,dir))
  test('Jungnang uses the same deck, points and platform on both routes '+dir,()=>{
    const [a,b]=routes
    for(let u=-1100;u<=440;u+=5){
      const p=a.c.frame(a.at(u)),q=b.c.frame(b.at(u))
      assert.ok(Math.hypot(p.x-q.x,p.y-q.y,p.z-q.z)<.35,'shared deck at '+u)
      assert.ok(Math.abs(gapAt(a.c,a.at(u))-gapAt(b.c,b.at(u)))<.01)
    }
    for(const {c,st,at} of routes){
      assert.equal(st.platform,dir===1?'1':'2')
      assert.equal(st.side,-1)
      assert.equal(st.siding,'through')
      assert.equal(gapAt(c,st.d),14.5)
      assert.equal(c.frame(st.d).y,26.5)
      for(const [side,join] of [[-1,-185],[1,239]]){
        const d=turnoutEnd(c,st,side*dir),p=platformEnd(c,st,side*dir)
        assert.equal(d,at(join))
        assert.equal(p,at(side*105))
        assert.ok(Math.abs(sidingAt(c,d))<1e-8)
        assert.equal(sidingAt(c,p),4.95)
        const axis=x=>sidingAt(c,x)
        const {toe,crossing}=switchGeometry(d,p,axis,c.line.train.gauge)
        assert.ok(Math.abs(axis(toe)-.069)<.001)
        assert.ok(Math.abs(axis(crossing)-1.502)<.001)
        assert.ok((toe-crossing)*dir*side>10)
      }
      const batch={course:c,box(){},sweep(){},frame:d=>c.frame(d)}
      for(const offset of [-535,-150,310])assert.ok(jungangViaduct(batch,at(offset)-10,at(offset)+10))
      assert.equal(jungangViaduct(batch,at(-250)-10,at(-250)+10),false)
    }
  })

  test('Track mesh and overhead end together at both Jungnang switches '+dir,()=>{
    for(const {c,at} of routes)for(const offset of [-190,-165,0,218,246]){
      const d=at(offset),mid=d+.05,b=trackSection(c,kit,d,d+.1)
      const gap=gapAt(c,mid),x=sidingAt(c,mid)
      const axes=offset<-185||offset>239?[0,gap]:[0,x,gap-x,gap]
      const head=b.group.children.find(m=>m.material?.name==='chrome'&&!m.isInstancedMesh)
      // Two railheads, six vertices per profile at each end of this slice.
      assert.equal(head.geometry.attributes.position.count,axes.length*2*6*2)
      const wires=[]
      for(const mesh of b.group.children){
        if(mesh.material?.name!=='base'||!mesh.isInstancedMesh)continue
        const matrix=new Matrix4()
        for(let i=0;i<mesh.count;i++){
          mesh.getMatrixAt(i,matrix)
          const point=new Vector3().setFromMatrixPosition(matrix)
          if(Math.abs(point.y-c.frame(mid).y-4.613)<.03)wires.push(point)
        }
      }
      assert.equal(wires.length,axes.length)
      for(const axis of axes){
        const p=overhead(c,mid,axis)
        assert.ok(wires.some(point=>point.distanceTo(b.coord(mid,p.x,p.y+.013))<.002))
      }
      b.dispose()
    }
  })

  test('Only non-stop express runs use the inner Jungang main '+dir,()=>{
    for(const {c,at} of routes){
      const key=c.line.code
      const index=db[key].stops.findIndex(([id])=>id==='K119')
      const express=runs(key).filter(r=>r[2]===key&&r[3]===dir&&r[1]==='급행')
      const pass=express.find(r=>r[4].some(([i,arr],j)=>i===index&&j&&!arr))
      const fast=route(key,dir,pass)
      assert.equal(fast.st.siding,'bypass')
      assert.equal(fast.c.track.service.times[index],undefined)
      assert.equal(sidingAt(fast.c,fast.st.d),-4.95)
      for(let u=-260;u<=260;u+=2){
        const p=c.place(at(u),sidingAt(c,at(u))),q=fast.c.frame(fast.at(u))
        assert.ok(Math.hypot(p.x-q.x,p.y-q.y,p.z-q.z)<.9,'mapped main at '+u)
      }
      if(key==='Kc'){
        const stopping=express.find(r=>r[4].some(([i,arr])=>i===index&&arr))
        const local=route(key,dir,stopping)
        assert.equal(local.st.siding,'through')
        assert.ok(local.c.track.service.times[index])
      }
    }
  })
}
