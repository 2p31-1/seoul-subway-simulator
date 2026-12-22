import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {noryangjinAprons,openStation,stationDoors} from '../src/scene/openStation.ts'
import {Batch} from '../src/scene/geometry.ts'
import {hanLayout,hanSiding} from '../src/scene/han.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {platformEnd,switches} from '../src/scene/turnout.ts'
import {waysidePlan} from '../src/scene/waysidePlan.ts'
import {origin,span} from '../src/scene/catenary.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const labels={korail:true,ads:[],nameFor:()=>''}
test('Fixed glass carries its operator mark on the passenger side of either platform edge',()=>{
  const c=course('K2',1)
  for(const side of [-1,1]){
    const b=new Batch(c,{}),glass=[],marks=[]
    b.sweep=()=>{}
    b.box=(key,d,x)=>{if(key==='glass')glass.push([d,x])}
    b.face=(key,d,x,y,w,h,yaw)=>{if(key==='operator')marks.push([d,x,yaw])}
    stationDoors(b,{...labels,operator:'operator'},[0],side*1.65,side,1.1,1.96,0,-8,8)
    assert.equal(marks.length,2)
    for(const [d,x,yaw] of marks){
      const [,pane]=glass.find(([at])=>at===d)
      assert.ok((x-pane)*side>0&&Math.sin(yaw)*side>0)
    }
  }
})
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
      const b=new Batch(c,{has:()=>true}),full=gapAt(c,st.d),gap=st.siding==='outer'?sidingAt(c,st.d):full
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
      if(key==='depot ballast'){
        const [x,y,z]=m.slice(12,15)
        // Only the running-road cut and the first part of the access
        // track follow the direction-dependent approach elevation.
        const dx=-Math.sin(1.91694508),dz=-Math.cos(1.91694508)
        const t=(x+16016)*dx+(z+1380.1)*dz,q=(z+1380.1)*dx-(x+16016)*dz
        const approach=Math.hypot(m[0],m[1],m[2])>4||t>=374&&t<483.2&&q<5+(t-374)*.4
        roads.push(approach?[x,z]:[x,y,z])
      }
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
      let roof=0,panels=0,extent=0,stairs,passage
      const piers=[]
      b.add=(_,key,m)=>assert.ok(m.elements.every(Number.isFinite),name+' '+key)
      const pole=b.pole.bind(b)
      b.pole=(key,d,x,y,r,...args)=>{
        if(key==='cement'&&y<0)piers.push([d,r])
        pole(key,d,x,y,r,...args)
      }
      b.sweep=(key,a,z,profile)=>{
        if(key==='glass')roof=Math.max(roof,...profile.map(p=>p[1]))
        if(key==='cement')extent=Math.max(extent,z-a)
      }
      b.face=key=>{if(key==='exterior')panels++}
      b.box=(key,d,x,y,w,h,l)=>{
        if(key==='rubber'&&l===14.02)stairs=d
        if(key==='cement'&&Math.abs(l-9.09)<1e-6)passage=d
        if(key==='cement'&&y===.096&&w===.72&&(st.siding||st.side>0)){
          assert.ok(aprons.every(p=>x+w/2<p.left||x-w/2>p.right),name+' mast on platform')
        }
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
      if(name==='부발'||name==='여주'){
        assert.ok(Number.isFinite(passage))
        assert.ok(Math.abs(stairs-passage)<1e-6)
        assert.ok(piers.length>10)
        for(const [d,r] of piers)assert.ok(Math.abs(d-passage)>9.09/2+r,name+' pier in passage')
      }
    }
  }
})
test('Yeoju island ends and both sets of screen doors stay fixed across directions',()=>{
  // OSM 628199084/7 projected onto the local axis at the original stop node.
  for(const dir of [1,-1]){
    const c=course('Kh',dir),st=c.stations.find(s=>s.stop.code==='K420')
    const a=platformEnd(c,st,-1),z=platformEnd(c,st,1)
    const project=d=>{
      const p=c.frame(d)
      return (p.x-57549.6)*Math.sin(1.72)-(p.z-31429.8)*Math.cos(1.72)
    }
    assert.ok(Math.abs(project(dir===1?a:z)+111.5)<.1)
    assert.ok(Math.abs(project(dir===1?z:a)-29.8)<.1)
    const t=c.line.train
    const positions=Array.from({length:t.count},(_,i)=>
      t.doors.map(offset=>st.d-c.halfTrain+(i+.5)*t.length+offset)).flat()
    for(const side of [1,-1]){
      const b=new Batch(c,{}),doors=[]
      b.sweep=()=>{}
      b.box=(key,d)=>{if(key==='light')doors.push(d)}
      const x=side===1?st.edge:gapAt(c,st.d)-st.edge
      stationDoors(b,labels,positions,x,side,t.floor-.026,1.96,0,a,z)
      assert.equal(doors.length,positions.length*3)
      const centre=side===1?st.d:a+z-st.d
      for(const [i,d] of positions.entries())assert.ok(Math.abs(doors[3*i+1]-centre-(d-st.d))<.001)
    }
  }
})
test('Gyeonggang long platforms clear trains, turnouts, masts and signal posts in both directions',()=>{
  for(const dir of [1,-1]){
    const c=course('Kh',dir)
    for(const [name,metres] of [['곤지암',138],['부발',180.2],['여주',141.3]]){
      const st=c.stations.find(x=>x.stop.name===name)
      const a=platformEnd(c,st,-1),z=platformEnd(c,st,1)
      assert.ok(Math.abs(z-a-metres)<.01,name)
      assert.ok(st.d-a>=c.halfTrain+5&&z-st.d>=c.halfTrain+5)
      if(name==='부발')assert.ok(Math.abs(platformEnd(c,st,-dir)-st.d+dir*107.6)<.01)
      const gap=gapAt(c,st.d),siding=sidingAt(c,st.d)
      for(let i=0;i<=200;i++){
        const d=a+(z-a)*i/200
        assert.ok(Math.abs(gapAt(c,d)-gap)<.001,name+' return road')
        assert.ok(Math.abs(sidingAt(c,d)-siding)<.001,name+' siding')
      }
      const markers=waysidePlan(c).filter(m=>!('reverse' in m))
      assert.ok(!markers.some(m=>(m.post??m.d)>a-1&&(m.post??m.d)<z+1),name)
      const signals=markers.filter(m=>m.kind==='signal'&&m.signal.station===st.index)
      for(const edge of [a,z]){
        const signal=signals.find(m=>Math.abs(m.d-edge)<32)
        assert.ok(signal,name+' departure signal')
        const k=(signal.d-origin)/span
        assert.ok(Math.abs(k-Math.round(k))*span>1.19,name+' signal vs catenary support')
      }
      if(!siding)continue
      const b=new Batch(c,{}),machines=[]
      b.sweep=()=>{}
      b.box=(key,d)=>{if(key==='cement')machines.push(d)}
      switches(b,a-180,z+180,d=>gapAt(c,d),d=>sidingAt(c,d))
      assert.equal(machines.length,4,name)
      assert.equal(machines.filter(d=>d<a-140).length,2)
      assert.equal(machines.filter(d=>d>z+140).length,2)
    }
  }
})
