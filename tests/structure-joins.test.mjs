import assert from 'node:assert/strict'
import test from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {spans} from '../src/scene/bridges.ts'
import {bridgeRoads} from '../src/scene/seoul-land.ts'
import {metroDeckLevel,seoulBridge} from '../src/scene/seoul-bridges.ts'
import {auditBridge} from '../scripts/seoul/audit-structures.mjs'

const [source]=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-streets.bin',import.meta.url))))
function route(key,dir){
  const start=dir===1||key==='K2'?0:db[key].stops.length-1
  const {plan,tracks}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}

for(const key of ['K2','K3','K4'])for(const dir of [-1,1]){
  test(key+' '+dir+' has continuous deck edges, bearings and four matching road approaches',()=>{
    const c=route(key,dir)
    for(const span of spans(c)){
      const result=auditBridge(c,span)
      assert.equal(result.failed,0,JSON.stringify(result.issues))
      assert.ok(result.counts.panels>100)
      if(c.frame(span.mid).x<0)continue // Dangsan has no shared road deck
      assert.ok(result.counts.bearings>=40)
      assert.equal(result.counts.ends,4)
      const roads=bridgeRoads(c,source)
      const ends=[]
      for(const rows of Object.values(roads))for(const row of rows){
        for(const i of [0,2]){
          const x=row[i],z=row[i+1],y=metroDeckLevel(c,row,x,z)
          if(y!==undefined)ends.push({x,z,y})
        }
      }
      assert.equal(ends.length,4)
      for(const d of [span.a,span.b]){
        const f=c.frame(d)
        const approach=ends.filter(o=>Math.hypot(o.x-f.x,o.z-f.z)<20)
        assert.equal(approach.length,2)
        const xs=approach.map(({x,z,y})=>{
          assert.ok(Math.abs(f.y+.645-y)<.001)
          assert.ok(Math.abs((x-f.x)*f.dx+(z-f.z)*f.dz)<.001)
          return (z-f.z)*f.dx-(x-f.x)*f.dz
        })
        assert.ok(Math.abs(Math.abs(xs[0]-xs[1])-(key==='K2'?14.52:21.52))<.001)
      }
    }
  })
}

test('missing bearings or outer parapets cause the bridge audit to fail',()=>{
  const c=route('K4',1)
  const draw=(b,start,end)=>{
    const box=b.box.bind(b),sweep=b.sweep.bind(b)
    b.box=(material,d,...args)=>{
      if(d===start&&material==='rubber')return
      box(material,d,...args)
    }
    b.sweep=(material,a,z,profile,...rest)=>{
      if(material!=='cement')sweep(material,a,z,profile,...rest)
    }
    seoulBridge(b,start,end)
  }
  const result=auditBridge(c,spans(c)[0],undefined,draw)
  assert.ok(result.issues.some(o=>o.kind==='bearing'&&o.gap>.1))
  assert.ok(result.issues.some(o=>o.kind==='missing-parapet'))
})
