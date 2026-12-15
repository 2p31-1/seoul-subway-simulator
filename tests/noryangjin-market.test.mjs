import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Box3,MeshBasicMaterial} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {noryangjinMarket as boundary} from '../src/scene/noryangjin-market.ts'
import {noryangjinMarket as market} from '../src/scene/seoul-landmarks.ts'
import {hanLayout,hanSiding} from '../src/scene/han.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
const kit={material(name){const m=new MeshBasicMaterial();m.name=name;return m}}

for(const dir of [1,-1])for(const [code,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행']]){
  test('the Noryangjin boundary stays north of the whole yard on '+code+' '+type+' '+dir,()=>{
    const run=runs.find(r=>r[2]===code&&r[1]===type&&r[3]===dir&&r[4].some(x=>x[0]===38))
    const {plan,tracks}=departure(db,code,run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks),d=c.track.han.noryangjin
    const b=new Batch(c,kit),walls=[]
    const block=b.block.bind(b)
    b.block=(key,x,y,z,w,height,depth,...rest)=>{
      if(key==='cement'&&height===12)walls.push({x,y,z,w,depth})
      block(key,x,y,z,w,height,depth,...rest)
    }
    const start=Math.floor((d-500)/60)*60
    for(let i=start;i<d+500;i+=60)boundary(b,i,i+60)
    const concrete=walls.filter(w=>w.depth===.37).sort((a,b)=>b.x-a.x)
    assert.equal(concrete.length,70)
    for(const [j,p] of concrete.entries()){
      const n=-255+j*6
      const at=d+dir*n,track=c.frame(at)
      const offset=dir*((p.z-track.z)*track.dx-(p.x-track.x)*track.dz)
      const outer=Math.max(...[...hanLayout(c,at).positions,...hanSiding(c,at)].map(x=>x*dir))
      assert.ok(offset>outer+3.5)
      assert.ok(p.y+6-track.y>1&&p.y+6-track.y<2.5)
      if(j)assert.ok(Math.abs(Math.hypot(p.x-concrete[j-1].x,p.z-concrete[j-1].z)-p.w)<1e-6)
    }
    const bounds=new Box3().setFromObject(b.finish().group)
    assert.ok(bounds.max.y>c.frame(d).y+17&&bounds.min.z<5575)
    b.dispose()
  })
}

test('the city layer supplies one market with lit glazing after dark even outside the station batches',()=>{
  const counts=[]
  for(const mode of ['day','night']){
    const b=new Batch({track:{}},kit)
    boundary(b,0,60)
    assert.equal(b.finish().group.children.length,0)
    market(b,20,mode)
    const group=b.finish().group
    counts.push(group.children.filter(m=>m.material.name==='light').reduce((n,m)=>n+m.count,0))
    assert.ok(new Box3().setFromObject(group).max.z<5745)
    b.dispose()
  }
  assert.equal(counts[0],0)
  assert.ok(counts[1]>20)
})
