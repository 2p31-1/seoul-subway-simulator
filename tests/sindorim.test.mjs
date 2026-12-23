import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {guroLayout} from '../src/scene/guro-yard.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
const services=[['K1','일반',1],['K1S','급행',1],['K1','급행',3],['K1D','일반·급행선',3],['K1G','일반',3]]
for(const dir of [-1,1])for(const [key,type,pair] of services){
  test(`Sindorim ${key} ${type} ${dir} keeps three platforms and two open through tracks`,()=>{
    const run=runs.find(r=>r[1]===type&&r[2]===key&&r[3]===dir&&r[4].some(([i])=>db[key].stops[i][0]==='140'))
    const {plan,tracks}=departure(db,key,run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.code==='140')
    const number=pair+Number(dir>0)
    assert.equal(st.platform,String(number))
    assert.equal(c.doorSide(st),number===1?-1:1)
    const {positions}=guroLayout(c,st.d)
    const roads=[0,2,4,7,9,10].map(i=>positions[i])
    assert.equal(new Set(roads).size,6)
    assert.equal(roads[number-1],0)
    const station=new Station(c,{},st,{},null,{})
    const boxes=[],animated=[],gates=new Map(),extensions=[],posts=[]
    for(const b of [station.batch,station.slideA,station.slideB,station.steps]){
      b.add=()=>{}
      b.box=(key,d,x,y,w,h,l)=>{
        if(b===station.slideA&&key==='glass')animated.push({d,x})
        if(key==='rubber'&&w===.241&&l===.44)gates.set(x,(gates.get(x)??0)+1)
        if(b!==station.steps&&y-h/2<5.5&&y+h/2>.27)boxes.push({d,x,w,key,clearance:y-h/2>4.5?1.2:1.57})
      }
      b.pole=(key,d,x,y,r)=>{if(key==='paint'&&r===.19)posts.push(x)}
      b.sweep=(key,a,z,points)=>{
        if(key==='cement'&&z-a>120&&z-a<130)extensions.push({a,z,points})
      }
    }
    station.platform()
    station.platformDoors()
    station.canopy()
    assert.equal(station.aprons.length,3)
    assert.deepEqual(station.aprons.map(p=>p.fence),[dir,dir,0])
    assert.equal(gates.size,4)
    for(const [x,count] of gates){
      assert.equal(count,40)
      assert.ok(roads.slice(0,4).some(q=>Math.abs(Math.abs(q-x)-st.edge-.18)<.001))
    }
    // Two rows of round posts on every platform, 2.4 m from both edges.
    for(const {left,right} of station.aprons)for(const x of [left+2.4,right-2.4])
      assert.ok(posts.filter(q=>Math.abs(q-x)<.001).length>=8)
    assert.equal(extensions.length,2)
    assert.ok(extensions.every(({a,z})=>((a+z)/2-st.d)*dir< -105))
    assert.equal(animated.length,key==='K1G'?16:40)
    assert.ok(animated.every(({d,x})=>Math.sign(x)===st.side&&Math.abs(d-st.d)<c.halfTrain))
    for(const d of [st.d-105,st.d,st.d+105]){
      const {positions}=guroLayout(c,d)
      for(const q of positions){
        for(const {left,right} of station.aprons)
          assert.ok(q<=left-st.edge+.001||q>=right+st.edge-.001)
        const obstacle=boxes.find(b=>Math.abs(b.x-q)-b.w/2<b.clearance)
        assert.equal(obstacle,undefined)
      }
    }
  })
}
