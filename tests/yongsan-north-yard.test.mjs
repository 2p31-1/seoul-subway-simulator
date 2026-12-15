import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {test} from 'node:test'
import {gunzipSync} from 'node:zlib'
import {Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {support,supports} from '../src/scene/catenary.ts'
import {Batch} from '../src/scene/geometry.ts'
import {hanLayout,hanSiding} from '../src/scene/han.ts'
import {yongsanFlyover} from '../src/scene/yongsan-flyover.ts'
import {yongsanNorthAxes,yongsanNorthMapped,yongsanNorthYard} from '../src/scene/yongsan-north-yard.ts'
import {yongsanTracks} from '../src/scene/yongsan-tracks.ts'

const runs=JSON.parse(gunzipSync(readFileSync('public/data/service/K1-0.bin')))
function booked(code,type,dir){
  const run=runs.find(r=>r[1]===type&&r[2]===code&&r[3]===dir&&r[4].some(x=>x[0]===38))
  const {plan,tracks}=departure(db,code,run[4][0][0],dir,{run,at:0,runs:[],day:0})
  return new Course(plan.line,dir,tracks)
}

for(const dir of [1,-1])for(const [code,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행']]){
  test(`Yongsan ${type} ${dir} joins the ten ground roads through the north ladder`,()=>{
    const c=booked(code,type,dir),hub=yongsanTracks(c),b=new Batch(c,{})
    const at=s=>hub.yongsan+dir*s
    const spans=[],poles=[],rails=[]
    const a=Math.min(at(-1100),at(-260)),z=Math.max(at(-1100),at(-260))
    b.sweep=(key,u,v,_,color,tile,step,axis,lum,banked,stretch)=>{
      if(key==='stone'&&!stretch)spans.push({u,v,axis})
      if(key==='chrome')rails.push(axis)
    }
    b.add=(_,key,m)=>{
      const e=m.elements
      assert.ok(e.every(Number.isFinite))
      // Vertical wall piers, abutments, post foundations and masts.
      if(Math.abs(e[5])<1||Math.abs(e[4])+Math.abs(e[6])>.01)return
      const w=Math.hypot(e[0],e[2])/2,l=Math.hypot(e[8],e[10])/2
      poles.push({x:e[12],y:e[13],z:e[14],h:Math.abs(e[5])/2,w,l,inverse:m.clone().invert()})
    }
    yongsanNorthYard(b,a,z)
    assert.equal(rails.length,spans.length*2)
    assert.ok(spans.length>=10)
    const section=d=>spans.filter(o=>o.u<=d&&d<=o.v)
    const near=(a,b)=>Math.abs(a-b)<.001
    for(const road of spans)for(const d of [road.u,road.v]){
      if(near(d,a)||near(d,z))continue
      const others=[0,3.86,...section(d).filter(o=>o!==road).map(o=>o.axis(d))]
      assert.ok(others.some(x=>near(x,road.axis(d))),'switch tip touches its parent rail')
    }
    const d=at(-260),layout=hanLayout(c,d)
    const station=[...layout.positions,...hanSiding(c,d).slice(0,-2)].sort((a,b)=>(a-b)*dir).slice(2)
    const ends=[0,3.86,...section(d).map(o=>o.axis(d))].sort((a,b)=>(a-b)*dir)
    assert.equal(ends.length,12)
    ends.forEach((x,i)=>assert.ok(near(x,station[i])))
    if(code==='K1'){
      const north=at(-1100)
      const incoming=section(north).map(o=>o.axis(north)).sort((a,b)=>(a-b)*dir)
      assert.equal(incoming.length,3)
      assert.ok(near(incoming[0],incoming[1]),'innermost track merges into the adjacent OSM road')
    }
    assert.equal(yongsanNorthAxes(c,at(-251)),undefined)
    assert.equal(yongsanNorthMapped(c,-758.4,3618.1),true)
    assert.equal(yongsanNorthMapped(c,-890,3532),false)
    yongsanFlyover(b,a-80,z+80)
    supports(a,z,d=>{
      const axes=yongsanNorthAxes(c,d)
      if(axes)support(b,d,axes,Math.min(...axes)-2.64,Math.max(...axes)+2.64)
    })
    const local=new Vector3()
    for(let s=-1100;s< -260;s+=2){
      const d=at(s),p=c.frame(d)
      const nearby=poles.filter(o=>o.y+o.h>p.y+.25&&o.y-o.h<p.y+4.4&&
        Math.abs((o.x-p.x)*p.dx+(o.z-p.z)*p.dz)<o.w+o.l+2)
      for(const x of [0,3.86,...section(d).map(o=>o.axis(d))]){
        const q=b.coord(d,x,2.2)
        for(const o of nearby){
          local.copy(q).applyMatrix4(o.inverse)
          const gap=Math.hypot(o.w*Math.max(0,2*Math.abs(local.x)-1),o.l*Math.max(0,2*Math.abs(local.z)-1))
          assert.ok(gap>=1.93,`pier or support at ${o.x}, ${o.z} blocks ${s}m, ${x}m`)
        }
      }
    }
  })
}
