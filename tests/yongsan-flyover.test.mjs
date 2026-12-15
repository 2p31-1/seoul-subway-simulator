import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {test} from 'node:test'
import {gunzipSync} from 'node:zlib'
import {Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {hanLayout,hanSiding} from '../src/scene/han.ts'
import {yongsanFlyover} from '../src/scene/yongsan-flyover.ts'
import {yongsanTracks} from '../src/scene/yongsan-tracks.ts'
import {departure} from '../src/seoul/network.ts'

const runs=JSON.parse(gunzipSync(readFileSync('public/data/service/K1-0.bin')))
function course(code,dir,type){
  const run=type&&runs.find(r=>r[1]===type&&r[2]===code&&r[3]===dir&&r[4].some(x=>x[0]===38))
  if(type)assert.ok(run)
  const {plan,tracks}=departure(db,code,run?run[4][0][0]:0,dir,run?{run,at:0,runs:[],day:0}:undefined)
  return new Course(plan.line,dir,tracks)
}

function inspect(c,from,to){
  const b=new Batch(c,{}),objects=[]
  const d=yongsanTracks(c).yongsan
  b.add=(_,key,m,color)=>{
    const e=m.elements
    assert.ok(e.every(Number.isFinite))
    const w=Math.hypot(e[0],e[1],e[2]),h=Math.hypot(e[4],e[5],e[6]),l=Math.hypot(e[8],e[9],e[10])
    if(h<.3&&key!=='steel')return
    objects.push({x:e[12],y:e[13],z:e[14],matrix:m.clone(),color,w,h,l})
  }
  // Exercise non-grid chunk boundaries in either driving direction.
  for(let a=from;a<to;a+=59){
    const u=d+c.dir*a,v=d+c.dir*Math.min(a+59,to)
    yongsanFlyover(b,Math.min(u,v),Math.max(u,v))
  }
  return objects
}

function clearance(points,objects){
  const local=new Vector3()
  for(const {x,y,z,w,h,l,matrix} of objects){
    if(h<1.1)continue
    const inverse=matrix.clone().invert()
    for(const p of points){
      if(y+h/2<p.y+.25||y-h/2>p.y+4.4||Math.abs(x-p.x)>l+w+2||Math.abs(z-p.z)>l+w+2)continue
      local.set(p.x,p.y+2.2,p.z).applyMatrix4(inverse)
      const gap=Math.hypot(Math.max(0,Math.abs(local.x)-.5)*w,Math.max(0,Math.abs(local.z)-.5)*l)
      assert.ok(gap>=1.93,`clearance ${gap} by structure at ${x}, ${z}`)
    }
  }
}

for(const dir of [1,-1]){
  for(const [code,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행']]){
    test(`Line 1 ${type} ${dir} clears the skew piers and the upper tracks reach the station fan`,()=>{
      const c=course(code,dir,type),hub=yongsanTracks(c)
      const objects=inspect(c,-760,-180)
      const centre=s=>c.frame(hub.yongsan+dir*s)
      clearance(Array.from({length:581},(_,j)=>centre(j-760)),objects)
      const d=hub.yongsan-180*dir
      const roads=[...hanLayout(c,d).positions,...hanSiding(c,d).slice(0,-2)].sort((a,b)=>(a-b)*dir)
      const ends=objects.filter(o=>o.color===0xb2b4ad).map(o=>new Vector3(0,0,-.5).applyMatrix4(o.matrix))
      for(const x of roads.slice(0,2)){
        for(const sign of [-1,1]){
          const target=new Batch(c,{}).coord(d,x+sign*.751,-.019)
          assert.ok(ends.some(p=>p.distanceTo(target)<.085),'both rails meet the yard at ground level')
        }
      }
    })
  }
  test(`Kc ${dir} has two green girders per upper track and no pier or mast inside a running road`,()=>{
    const c=course('Kc',dir),hub=yongsanTracks(c)
    const objects=inspect(c,-1008,-180)
    const beams=objects.filter(o=>o.color===0x44695d)
    for(const r of [hub.down,hub.up,hub.ktx,hub.spur]){
      const p=r.point((r.bridgeStart+r.bridgeEnd)/2)
      for(const sign of [-1,1]){
        const x=p.x-sign*p.dz*1.94,z=p.z+sign*p.dx*1.94
        assert.ok(beams.some(o=>Math.hypot(o.x-x,o.z-z)<2.6&&Math.abs(o.y-p.y+1.88)<.13))
      }
    }
    for(const name of ['down','up','ktx','spur','oneDown','oneUp']){
      clearance(hub[name].points,objects)
    }
    assert.deepEqual(inspect(c,410,510),[])
  })
}
