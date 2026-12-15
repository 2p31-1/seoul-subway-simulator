import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {noryangjinAprons,openStation} from '../src/scene/openStation.ts'
import {Batch} from '../src/scene/geometry.ts'
import {hanLayout,hanSiding} from '../src/scene/han.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const labels={korail:true,ads:[],nameFor:()=>''}
test('Yongsan and Noryangjin approach posts and platform extensions clear both running directions',()=>{
  for(const key of ['K1','K1S','Kc'])for(const dir of [1,-1]){
    const c=course(key,dir)
    for(const name of key==='Kc'?['용산']:['노량진','용산']){
      const st=c.stations.find(s=>s.stop.name===name)
      const b=new Batch(c,{}),gap=gapAt(c,st.d)
      b.add=()=>{}
      let checked=0
      const validate=(material,d,x,y,w,h)=>{
        const t=(d-st.d)*dir
        if(y+h/2<.48||y-h/2>4.42||Math.abs(t)<st.half)return
        const layout=hanLayout(c,d)
        const roads=layout?[...layout.positions,...hanSiding(c,d)]:[0,gapAt(c,d)]
        const clearance=Math.min(...roads.map(q=>Math.abs(q-x)))-w/2
        assert.ok(clearance>=c.line.train.width/2,
          `${name} ${key} ${dir} ${t}m ${material} clearance ${clearance}m`)
        checked++
      }
      b.pole=(material,d,x,y,r,h)=>validate(material,d,x,y,2*r,h)
      b.box=validate
      const aprons=name==='노량진'?noryangjinAprons(c,st):[{left:st.edge,right:gap-st.edge,fence:0}]
      openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
      assert.ok(checked>20)
    }
  }
})
test('Line 2 elevated sheds run across the track centre with a glazed ridge',()=>{
  for(const key of ['K2','K2S']){
    const c=course(key,1)
    for(const name of key==='K2S'?['성수']:['성수','뚝섬','구의','강변','잠실나루']){
      const st=c.stations.find(s=>s.stop.name===name)
      const b=new Batch(c,{}),full=gapAt(c,st.d),gap=st.siding==='outer'?sidingAt(c,st.d):full
      const x=st.side*st.edge,edge=st.side>0?gap-x:x-st.width
      const aprons=[
        {left:Math.min(x,edge),right:Math.max(x,edge),fence:st.side>0?0:-1},
        {left:full-Math.max(x,edge),right:full-Math.min(x,edge),fence:st.side>0?0:1}
      ]
      let ridge=false
      b.add=(_,key,matrix)=>assert.ok(matrix.elements.every(Number.isFinite),key)
      b.sweep=(key,a,z,points)=>{
        if(key==='glass'&&points.some(([q,y])=>Math.abs(q-full/2)<.001&&y>7.5))ridge=true
      }
      openStation(b,st,aprons,{...labels,korail:false},c.line.train.floor-.026,gap,()=>{})
      assert.ok(ridge,name)
    }
  }
})
test('Gaehwa depot remains on the same side from both directions, with a scissors before the turnout',()=>{
  const coordinates=[]
  for(const dir of [1,-1]){
    const c=course('K9',dir)
    const st=c.stations.find(s=>s.stop.code==='901')
    const gap=gapAt(c,st.d)
    const b=new Batch(c,{has:key=>['ballast','blade','depot ballast'].includes(key)})
    const roads=[],crossings=[]
    b.add=(_,key,matrix)=>{
      const m=matrix.elements
      assert.ok(m.every(Number.isFinite),key)
      if(key==='depot ballast')roads.push(m.slice(12,15))
    }
    b.sweep=(key,a,z,profile,color,tile,step,shift)=>{
      if(key==='chrome'&&shift){
        const center=st.d+215*dir
        assert.ok(a<center&&z>center)
        assert.ok(Math.abs(shift(center)-gapAt(c,center)/2)<.001)
        crossings.push(Math.sign(shift(z)-shift(a)))
      }
    }
    openStation(b,st,[{left:st.edge,right:gap-st.edge,fence:0}],
      {...labels,korail:false},c.line.train.floor-.026,gap,()=>{})
    assert.ok(roads.length>25)
    assert.deepEqual(crossings.sort(),[-1,-1,1,1])
    coordinates.push(roads)
  }
  assert.deepEqual(coordinates[0],coordinates[1])
})
test('Gyeonggang platform roofs and halls respect both directions and all four running tracks',()=>{
  for(const dir of [1,-1]){
    const c=course('Kh',dir)
    const elevated=c.stations.filter(st=>st.outside)
    assert.equal(elevated.length,8)
    for(const st of elevated){
      const name=st.stop.name
      const gap=gapAt(c,st.d),siding=sidingAt(c,st.d),edge=st.edge
      const wall=st.siding==='inner'?siding+edge:-st.width-edge
      const aprons=st.side>0?[{left:edge,right:gap-edge,fence:0}]:
        [{left:wall,right:-edge,fence:siding?0:-1},{left:gap+edge,right:gap-wall,fence:siding?0:1}]
      const b=new Batch(c,{has:key=>key==='ballast'})
      let roof=0,panels=0,extent=0
      b.add=(_,key,m)=>assert.ok(m.elements.every(Number.isFinite),name+' '+key)
      b.sweep=(key,a,z,profile)=>{
        if(key==='glass')roof=Math.max(roof,...profile.map(p=>p[1]))
        if(key==='cement')extent=Math.max(extent,z-a)
      }
      b.face=key=>{if(key==='exterior')panels++}
      b.box=(key,d,x,y,w,h)=>{
        if(y+h/2<.12||y-h/2>4.21)return
        const g=gapAt(c,d),s=sidingAt(c,d)
        for(const q of s?[0,g,s,g-s]:[0,g]){
          assert.ok(Math.abs(q-x)-w/2>=c.line.train.width/2-.001,
            name+' '+dir+' '+key+' at '+x+' obstructs '+q)
        }
      }
      openStation(b,st,aprons,{...labels,exterior:'exterior'},c.line.train.floor-.026,gap,()=>{})
      if(name==='삼동'||name==='경기광주'){
        assert.equal(extent,144)
        assert.ok(name==='삼동'?roof>8&&roof<9:roof>9)
      }else assert.ok(roof<7)
      assert.ok(panels>0,name)
    }
  }
})
