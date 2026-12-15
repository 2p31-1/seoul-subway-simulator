import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {guroStation,guroLayout} from '../src/scene/guro-yard.ts'
import {guroAprons} from '../src/scene/guro-station.ts'
import {openStation} from '../src/scene/openStation.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))

for(const dir of [1,-1])for(const [line,type] of [
  ['K1','일반'],['K1S','일반'],['K1','급행'],['K1D','일반·급행선'],['K1S','서울 급행'],['K1G','일반']
]){
  test(`Guro ${line} ${type} ${dir}: five platforms, mid-platform crossing and separate south hall`,()=>{
    const run=runs.find(r=>r[1]===type&&r[2]===line&&r[3]===dir)
    const {plan,tracks}=departure(db,line,run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.code==='141')
    const centre=guroStation(c),{positions}=guroLayout(c,centre)
    const aprons=guroAprons(c,st)
    assert.equal(aprons.length,5)
    const edges=aprons.flatMap(a=>a.fence===1?[a.left]:a.fence===-1?[a.right]:[a.left,a.right])
    assert.equal(edges.length,9)
    for(const x of positions.slice(0,9))
      assert.equal(edges.filter(edge=>Math.abs(Math.abs(x-edge)-st.edge)<.001).length,1)
    const b=new Batch(c,{}),boxes=[]
    b.add=()=>{}
    b.sweep=()=>{}
    b.box=(key,d,x,y,w,h,l)=>{
      assert.ok(w>0&&h>0&&l>0)
      const t=(d-centre)*dir
      boxes.push({key,t,x,y,w,h,l})
      if(y-h/2>4.52||y+h/2<.48||Math.abs(t)>145)return
      for(const rail of positions)assert.ok(Math.abs(rail-x)-w/2>=c.line.train.width/2,
        `${key} at ${t}m, x ${x}, width ${w} conflicts with road at ${rail}`)
    }
    openStation(b,st,aprons,{nameFor:()=>''},c.line.train.floor-.026,0,()=>{})
    const decks=boxes.filter(o=>o.w>12&&o.y>6.5&&o.y<7.5&&o.h>.8)
    const bridge=decks.filter(o=>o.t<0)
    assert.equal(bridge.length,1)
    assert.ok(Math.abs(bridge[0].t+21.6)<.2&&bridge[0].w>63&&bridge[0].l<7)
    for(const x of positions){
      const slab=decks.find(o=>o.t>0&&Math.abs(o.x-x)<o.w/2)
      assert.ok(slab)
      assert.ok(slab.t-slab.l/2>=124&&slab.t-slab.l/2<130)
      assert.ok(slab.t+slab.l/2>=143)
    }
    for(const a of aprons){
      const tops=boxes.filter(o=>o.key==='cement'&&Math.abs(o.x-(a.left+a.right)/2)<.01&&
        o.h<.4&&o.y+o.h/2>7.4).map(o=>Math.round(o.t)).sort((x,y)=>x-y)
      assert.equal(tops.length,3)
      assert.ok(tops[0]<-24&&tops[1]>-20&&tops[1]<-17&&tops[2]>123)
    }
  })
}
