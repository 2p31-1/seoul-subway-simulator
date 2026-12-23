import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {crossSection} from '../src/scene/wayside.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {openStation} from '../src/scene/openStation.ts'
import {stationHouses} from '../src/scene/stations/houses.ts'
import {viaductHouse,viaductStorey} from '../src/scene/stations/viaduct-house.ts'
import {hasCrossing,stationCrossing} from '../src/scene/stations/crossings.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
// Terrain keeps its rasters on the instance, as SeoulLand does.
class Land{
  level=12
  ground(){return this.level}
}
const labels={korail:true,ads:[],nameFor:()=>'',exterior:'exterior'}

test('Station houses, forecourts and viaduct storeys read the terrain they stand on',()=>{
  for(const key of ['Kf','Kc','KcS','KcN','KcD'])for(const dir of [1,-1]){
    const c=course(key,dir)
    vergeLand.set(c,new Land())
    let paved=0,storeys=0
    for(const st of c.stations){
      const b=new Batch(c,{ownSign(){}})
      const gap=gapAt(c,st.d)
      // Refuge tracks run outside the island platforms.
      const refuge=st.siding==='inner'?sidingAt(c,st.d):0,roads=[0,gap,refuge,gap-refuge]
      b.block=(material,x,y,z,w,h,l)=>{
        const {d,q}=crossSection(c,x,z,st.d)
        if(y-h/2>c.frame(d).y+6||y+h/2<c.frame(d).y+.4)return
        for(const road of roads)assert.ok(Math.abs(q-road)-w/2>1.9,`${st.stop.name} ${dir}: ${q} m, ${w} deep, road ${road}`)
      }
      b.add=()=>{}
      b.quad=(material,...corners)=>{
        if(material!=='paving-open')return
        for(const p of corners.slice(0,4))assert.ok(Math.abs(p.y-12.09)<1e-6)
        paved++
      }
      stationHouses(b,st,labels)
      if(!viaductHouse(key,st.stop.code))continue
      viaductStorey(b,st,-6,10,st.d-90,st.d+90,1.1,labels)
      storeys++
    }
    assert.ok(paved>(/Kc[ND]/.test(key)?30:50),`${key} ${dir}: ${paved} paving squares`)
    assert.equal(storeys,{Kf:4,Kc:3}[key]??0)
  }
})

test('Every station house is built with its station',()=>{
  const all={...labels,exit:'',led:'',platform:'',pole:'',upright:'',ads:['','','','']}
  const paving=(c,draw)=>{
    let n=0
    const b=new Batch(c,{has:()=>true,ownSign(){},dropSign(){},material:()=>({})})
    b.add=()=>{}
    b.quad=key=>{if(key==='paving-open')n++}
    draw(b)
    return n
  }
  for(const key of ['Kf','Kc','KcN','KcD']){
    const c=course(key,1)
    vergeLand.set(c,new Land())
    for(const st of c.stations){
      const houses=paving(c,b=>stationHouses(b,st,all))
      if(!houses)continue
      const gap=gapAt(c,st.d),e=st.edge
      const aprons=st.layout==='stacked'?[{left:e,right:e+st.width,fence:1}]:
        [{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
      assert.ok(paving(c,b=>openStation(b,st,aprons,all,1.11,gap,()=>{}))>=houses,`${key} ${st.stop.name}`)
    }
  }
})

test('Structures over the Gyeongchun tracks leave the running gauge open',()=>{
  for(const key of ['Kf','Kc'])for(const dir of [1,-1]){
    const c=course(key,dir)
    let seen=0
    for(const st of c.stations.filter(s=>hasCrossing(key,s.stop.code))){
      const b=new Batch(c,{}),gap=gapAt(c,st.d),f=1.11
      // Between islands the through tracks run down the middle.
      const wide=gap>20,roads=gap>10?[0,gap/2-2.15,gap/2+2.15,gap]:[0,gap],edge=wide?2.36:6.2
      const clear=(x,w,low)=>{
        if(roads.some(q=>Math.abs(q-x)<w/2+2))assert.ok(low>6,`${st.stop.name} ${dir}: ${low} m over the rail`)
        seen++
      }
      b.box=(material,d,x,y,w,h)=>clear(x,w,y-h/2)
      b.pole=(material,d,x,y,r,h)=>clear(x,2*r,y-h/2)
      b.rod=b.quad=b.sweep=()=>{}
      stationCrossing(b,st,-edge,gap+edge,st.d-90,st.d+90,st.d+5,st.d,f)
    }
    assert.ok(seen>20)
  }
})

test('U Line street stairs hang below the deck and meet the ground',async()=>{
  const {uLineStreet}=await import('../src/scene/stations/uline-street.ts')
  for(const dir of [1,-1]){
    const c=course('Kj',dir)
    vergeLand.set(c,{ground:()=>12})
    let flights=0
    for(const st of c.stations){
      const b=new Batch(c,{ownSign(){}}),rail=c.frame(st.d).y
      // Hall floor 4.6 m above the street, as in uline.ts.
      const base=12+4.6-rail
      let low=Infinity
      b.add=()=>{};b.quad=()=>{};b.rod=()=>{}
      b.face=()=>{flights++}
      b.box=(key,d,x,y,w,h)=>{
        assert.ok(y+h/2<-1,`${st.stop.name}: ${key} reaches ${y+h/2}`)
        low=Math.min(low,y-h/2)
      }
      uLineStreet(b,st,-6,10,st.d-15,st.d+15,Math.min(-6.4,base))
      if(low<Infinity)assert.ok(low>12-rail-1.2,`${st.stop.name}: ${low} under the ground`)
    }
    assert.ok(flights>20,`${dir}: ${flights}`)
  }
})
