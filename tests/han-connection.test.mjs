import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {hanLayout,onHan} from '../src/scene/han.ts'
import {seoulBridge} from '../src/scene/seoul-bridges.ts'
import {hanOverpass} from '../src/scene/seoul-roads.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
// East to west: B, A, D (both directions), C (both directions).
const roads=[]
for(const [key,type] of [['K1','급행'],['K1','일반'],['K1S','서울 급행']]){
  for(const dir of [1,-1]){
    const run=runs.find(r=>r[2]===key&&r[1]===type&&r[3]===dir&&r[4].some(x=>x[0]===38))
    const {tracks,plan}=departure(db,key,run[4][0][0],dir,{run,at:0,runs:[],day:0})
    roads.push(new Course(plan.line,dir,tracks))
  }
}

test('Han approaches agree with all six independently routed tracks',()=>{
  for(const c of roads)for(let m=-500;m<=1500;m+=10){
    const d=c.track.han.north+c.dir*m,p=c.frame(d)
    const {positions}=hanLayout(c,d)
    for(const [i,other] of roads.entries()){
      // Find the other track's intersection with the player's cross section.
      // The curved B approach is longer than the inside C tracks.
      let s=other.track.han.north+other.dir*m
      for(let j=0;j<5;j++){
        const q=other.frame(s)
        s-=((q.x-p.x)*p.dx+(q.z-p.z)*p.dz)/(p.dx*q.dx+p.dz*q.dz)
      }
      const q=other.frame(s)
      const offset=(q.z-p.z)*p.dx-(q.x-p.x)*p.dz
      const error=Math.abs(offset-positions[i])
      assert.ok(error<(onHan(c,d)?.9:3.2),`${c.track.han.road} ${c.dir} at ${m}m track ${i} off by ${error}m`)
      if(i)assert.ok(c.dir*(positions[i]-positions[i-1])>3.5)
    }
  }
})

test('both Han travel directions close all four trusses over supported end beams',()=>{
  for(const c of roads.slice(2,4)){
    const {south,north}=c.track.han
    const batch=new Batch(c,{})
    const end=[],piers=[]
    batch.add=()=>{}
    batch.box=(key,d,x,y,w,h)=>{
      const box={key,x,top:y+h/2,bottom:y-h/2,w}
      if(d===south)end.push(box)
      if(key==='column')piers.push({d,...box})
    }
    seoulBridge(batch,Math.min(north,south),Math.max(north,south))
    const p=hanLayout(c,south).positions
    for(const [i,j] of [[0,0],[1,1],[2,3],[4,5]]){
      const x=(p[i]+p[j])/2
      const beam=end.find(b=>b.key==='paint'&&b.x===x&&b.top<0)
      const portal=end.find(b=>b.key==='paint'&&b.x===x&&b.top>7)
      assert.ok(beam&&portal)
      for(const side of [-1,1]){
        const edge=x+side*beam.w/2
        assert.ok(end.some(b=>b.x===edge&&b.bottom<=0&&b.top>=portal.bottom))
        const cap=end.find(b=>b.key==='cement'&&b.x===x&&b.top<beam.bottom)
        assert.ok(end.some(b=>b.key==='steel'&&Math.abs(b.x-edge)<1&&b.top>=beam.bottom&&b.bottom<=cap.top))
      }
    }
    // One shared support under the close-set A/B approaches at Yongsan.
    assert.equal(piers.filter(b=>b.d===north).length,3)
    assert.equal(piers.filter(b=>b.d===south).length,4)
  }
})

test('mapped overpasses keep their girders above the portal masts on all six routes',()=>{
  for(const c of roads){
    const h=c.track.han
    for(const [x,z,d] of [[-1789,4570,h.north-c.dir*177],[-2917,5709,h.south+c.dir*350]]){
      const level=hanOverpass(c,x,z,38)
      assert.ok(level-1.63>c.frame(d).y+7.3)
      assert.equal(hanOverpass(c,x,z,0),undefined)
    }
    assert.equal(hanOverpass(c,-2600,5400,38),undefined)
  }
})

test('distant Han spans retain structural members while culling small fittings',()=>{
  const c=roads[2],{north,south}=c.track.han
  const material=new T.MeshBasicMaterial()
  const b=seoulBridge(new Batch(c,{material:()=>material}),north,south)
  const camera=new T.PerspectiveCamera()
  b.group.updateMatrixWorld()
  const triangles=d=>{
    const p=c.frame(d)
    camera.position.set(p.x,p.y,p.z)
    camera.updateMatrixWorld()
    b.group.traverse(o=>{if(o.isLOD)o.update(camera)})
    let count=0
    b.group.traverseVisible(o=>{if(o.isInstancedMesh)count+=o.count*o.geometry.index.count/3})
    return count
  }
  const far=triangles(north-500)
  assert.ok(far>0)
  for(const d of [north,(north+south)/2,south])assert.ok(triangles(d)>far)
  assert.equal(triangles(south+500),far)
  b.dispose()
  material.dispose()
})
