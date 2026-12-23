import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {platformEnd} from '../src/scene/turnout.ts'
import {forms,gyeonginForm,gyeonginHallRow,hallsOver,soffitAt} from '../src/scene/stations/gyeongin-halls.ts'
import {dongincheonBridge,dongincheonLift} from '../src/scene/stations/dongincheon.ts'
import {osanCentre,osanColumns} from '../src/scene/stations/osan-centre.ts'
import {gyeonginAprons} from '../src/scene/gyeongin-station.ts'
import {gyeonginStation} from '../src/scene/stations/gyeongin.ts'
import {fourAprons,suwonMain,wideRoad,wideRow,wideYards} from '../src/scene/wide-yards.ts'
import {besideIsland,daebangAprons} from '../src/scene/daebang-platforms.ts'
import {splitAprons} from '../src/scene/split-side.ts'
import {gunzipSync} from 'node:zlib'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8'))
const labels={korail:true,ads:[],nameFor:()=>''}
function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
// Both platforms of the station as the scene builds them.
function aprons(c,st){
  const gap=gapAt(c,st.d),siding=sidingAt(c,st.d)
  if(c.line.code==='K1'&&st.layout==='twin')return gyeonginAprons(st,gap,siding).map(p=>({...p,fence:0}))
  const apart=splitAprons(c,st)??fourAprons(c,st)
  if(apart)return apart
  const roads=[0,gap,siding,gap-siding],w=st.width
  if(st.layout==='island'){
    const far=siding>0?siding:gap,first={left:st.edge,right:far-st.edge,fence:0}
    return siding>0?[first,{left:gap-siding+st.edge,right:gap-st.edge,fence:0}]:[first]
  }
  if(st.layout!=='side')return []
  const three=daebangAprons(c,st)
  if(three)return three
  if(st.siding==='inner')return [{left:siding+st.edge,right:-st.edge,fence:0},{left:gap+st.edge,right:gap-siding-st.edge,fence:0}]
  const lo=Math.min(...roads),hi=Math.max(...roads)
  return [{left:lo-st.edge-w,right:lo-st.edge,fence:-1},{left:hi+st.edge,right:hi+st.edge+w,fence:1}]
}

test('Line 1 surface stations keep every running road clear of posts, stairs and halls',()=>{
  let built=0
  const faults=[]
  for(const key of ['K1','K1S','K1D'])for(const dir of [1,-1]){
    const c=course(key,dir)
    for(const st of c.stations){
      if(!gyeonginForm(c,st))continue
      const sides=aprons(c,st)
      if(!sides.length)continue
      const b=new Batch(c,new Map()),a=platformEnd(c,st,-1),z=platformEnd(c,st,1)
      const bad=[]
      const check=(kind,d,left,right,low,high)=>{
        assert.ok([d,left,right,low,high].every(Number.isFinite),`${st.stop.name} ${kind}`)
        if(high<.6||low>4.25)return
        const gap=gapAt(c,d),siding=sidingAt(c,d)
        for(const x of [0,gap,siding,gap-siding])
          if(right>x-1.55&&left<x+1.55)bad.push([kind,(d-st.d).toFixed(1),left.toFixed(2),right.toFixed(2),low.toFixed(2),high.toFixed(2)].join(' '))
      }
      b.add=b.face=b.quad=b.rod=()=>{}
      b.box=(key,d,x,y,w,h)=>check('box '+key,d,x-w/2,x+w/2,y-h/2,y+h/2)
      b.pole=(key,d,x,y,r,h)=>check('pole '+key,d,x-r,x+r,y-h/2,y+h/2)
      b.pipe=()=>{}
      b.sweep=(key,from,to,line,color,u,step,axis)=>{
        for(const d of [from,(from+to)/2,to])for(let i=1;i<line.length;i++){
          const o=axis?.(d)??0,[p,q]=[line[i-1],line[i]]
          check('sweep '+key,d,Math.min(p[0],q[0])+o,Math.max(p[0],q[0])+o,Math.min(p[1],q[1]),Math.max(p[1],q[1]))
        }
      }
      gyeonginStation(b,st,sides,labels,1.07)
      if(bad.length)faults.push(`${key} ${dir} ${st.stop.name} (${bad.length}): ${bad[0]}`)
      assert.ok(z>a)
      built++
    }
  }
  assert.deepEqual(faults,[])
  assert.ok(built>=80,String(built))
})

test('Station halls replace existing city rows and carry the wires at one height',()=>{
  const rows=JSON.parse(gunzipSync(readFileSync('public/data/seoul-buildings.bin')))
  const centres=new Set(rows.map(r=>r[0]+','+r[1]))
  let found=0
  for(const key of centres){
    const [x,z]=key.split(',').map(Number)
    if(gyeonginHallRow(x,z))found++
  }
  assert.equal(found,57)
  for(const dir of [1,-1]){
    const c=course('K1S',dir)
    for(const st of c.stations){
      const hall=gyeonginForm(c,st)?.hall
      if(!hall)continue
      assert.ok(hall.from<hall.to&&hall.left<0&&hall.right>0&&hall.top>10,st.stop.name)
      assert.equal(soffitAt(c,st.d+dir*(hall.from+hall.to)/2),6.46)
    }
    assert.ok(hallsOver(c).length>=18)
  }
  assert.equal(gyeonginForm(course('K2',1),course('K2',1).stations[0]),undefined)
  assert.ok(Object.keys(forms).length>=40)
})

test('Columns of the Osan transfer centre stand between the mapped tracks',()=>{
  const rails=Object.values(JSON.parse(gunzipSync(readFileSync('public/data/seoul-yards.bin')))).flat()
  const c=course('K1S',1),st=c.stations.find(s=>s.stop.code==='P160')
  let seen=0
  for(let u=osanCentre.from+2;u<osanCentre.to;u+=4){
    const f=c.frame(st.d+u),mid=gapAt(c,st.d+u)/2
    for(const [x0,z0,x1,z1] of rails){
      const du=(x1-x0)*f.dx+(z1-z0)*f.dz,t=-((x0-f.x)*f.dx+(z0-f.z)*f.dz)/du
      if(!(t>=0&&t<1))continue
      const v=-(x0+(x1-x0)*t-f.x)*f.dz+(z0+(z1-z0)*t-f.z)*f.dx-mid
      if(Math.abs(v)>60)continue
      seen++
      for(const x of osanColumns)assert.ok(Math.abs(v-x)>2.6,`${u} rail ${v} column ${x}`)
    }
  }
  assert.ok(seen>50)
})

test('Seokgye is one island, and Kwangwoon University one island for trains to Seoul',()=>{
  for(const key of ['K1','K1S','K1D'])for(const dir of [1,-1]){
    const stops=course(key,dir).stations,at=code=>stops.find(s=>s.stop.code===code)
    assert.equal(at('120').layout,'island',key+dir)
    assert.equal(at('119').layout,dir===1?'island':'side',key+dir)
    for(const code of ['118','121'])assert.equal(at(code).layout,'side',key+code)
  }
})

test('Hankuk University of Foreign Studies has an island with one open face and platform 1 outside',()=>{
  for(const key of ['K1','K1S','K1D']){
    const [south,north]=[1,-1].map(dir=>{
      const c=course(key,dir),st=c.stations.find(s=>s.stop.code==='122')
      assert.ok(Math.abs(gapAt(c,st.d)-8.5)<.01,key)
      assert.equal(st.side,dir,key)
      return {st,list:splitAprons(c,st)}
    })
    // The same two platforms, seen from the other road.
    assert.deepEqual(south.list.map(p=>[8.5-p.right,8.5-p.left,-p.fence].map(v=>+v.toFixed(3))).reverse(),
      north.list.map(p=>[p.left,p.right,p.fence].map(v=>+v.toFixed(3))),key)
    assert.equal(south.list[0].fence,1)
  }
})

test('Stations with two islands north of Changdong stop on the mapped main pair',()=>{
  for(const key of ['K1','K1S'])for(const dir of [1,-1]){
    const c=course(key,dir),at=code=>c.stations.find(s=>s.stop.code===code)
    for(const code of ['101','103','104','105','107','110','113','116']){
      const st=at(code),list=aprons(c,st),outer=code==='110'&&dir===1
      assert.equal(st.siding,outer?'outer':'inner',code)
      assert.equal(list.length,2,code)
      for(const p of list)assert.ok(p.right-p.left>8.5&&p.fence===0,code)
      // Main roads next to each other, 4 to 7 m apart on the map.
      if(!outer)assert.ok(gapAt(c,st.d)<5&&sidingAt(c,st.d)<-11,code)
    }
    if(key==='K1S'){
      assert.equal(at('P169').siding,'outer')
      for(const code of ['P174','P176','P177']){
        assert.equal(at(code).siding,'inner',code)
        assert.deepEqual(aprons(c,at(code)).map(p=>p.fence),[0,0],code)
      }
      // Asan: two wide islands between the Line 1 roads.
      const asan=at('P172')
      assert.equal(asan.siding,'outer')
      assert.ok(gapAt(c,asan.d)>32)
      for(const p of aprons(c,asan))assert.ok(p.right-p.left>10.5)
    }
    assert.equal(at('123').siding,undefined)
    assert.equal(at('123').layout,'island')
  }
})

test('Daebang and Singil have an island between the express and local roads, and the mapped pair clears it',()=>{
  const yards=Object.values(JSON.parse(gunzipSync(readFileSync('public/data/seoul-yards.bin')))).flat()
  const runs=JSON.parse(gunzipSync(readFileSync('public/data/service/K1-0.bin')))
  for(const dir of [1,-1])for(const type of ['일반','급행']){
    const run=runs.find(r=>r[2]==='K1'&&r[1]===type&&r[3]===dir&&['영등포','대방','신길'].every(n=>r[4].some(([i])=>db.K1.stops[i][1]===n)))
    const {plan,tracks}=departure(db,'K1',run[4][0][0],dir,{run,at:0,runs:[],day:0}),c=new Course(plan.line,dir,tracks)
    for(const code of ['137','138']){
      const st=c.stations.find(s=>s.stop.code===code),list=daebangAprons(c,st)
      assert.deepEqual(list.map(p=>p.fence),[-1,0,1],code)
      const island=list[1]
      assert.ok(island.right-island.left>8.5)
      // The player's own road is at one face of the island or of a side platform.
      assert.ok(list.some(p=>Math.abs(p.left-st.edge)<.01||Math.abs(p.right+st.edge)<.01))
      const p=c.frame(st.d),own=[0,gapAt(c,st.d)],seen=new Set()
      for(const row of yards){
        if(Math.hypot(row[0]-p.x,row[1]-p.z)>130)continue
        const moved=besideIsland(c,row)
        for(let u=0;u<=1;u+=.25){
          const x=moved[0]+(moved[2]-moved[0])*u,z=moved[1]+(moved[3]-moved[1])*u
          let d=st.d,q=c.frame(d)
          for(let i=0;i<4;i++){d+=(x-q.x)*q.dx+(z-q.z)*q.dz;q=c.frame(d)}
          const v=(z-q.z)*q.dx-(x-q.x)*q.dz
          // The player's roads are not drawn from the map.
          if(Math.abs(d-st.d)>100||own.some(o=>Math.abs(o-v)<2.2))continue
          for(const a of list)assert.ok(v<a.left-1.35||v>a.right+1.35,`${code} ${dir} ${type} ${(d-st.d).toFixed(0)} ${v.toFixed(2)}`)
          seen.add(Math.round(v))
        }
      }
      assert.ok(seen.size>=2,code)
    }
  }
})

test('Suwon has two low islands on four Gyeongbu roads between the Line 1 islands',()=>{
  const yards=Object.values(JSON.parse(gunzipSync(readFileSync('public/data/seoul-yards.bin')))).flat()
  for(const dir of [1,-1]){
    const c=course('K1S',dir),st=c.stations.find(s=>s.stop.code==='P155'),list=aprons(c,st)
    assert.equal(list.length,2)
    for(let t=-100;t<=100;t+=20){
      const d=st.d+t*dir,gap=gapAt(c,d),inner=sidingAt(c,d)
      assert.ok(Math.abs(gap-64.2)<.01)
      const roads=[1,2,3,4].map(n=>wideRoad(c,st,d,n)).sort((a,b)=>a-b)
      // Cars are 3.2 m wide. Neighbours keep at least 4 m from centre to centre.
      const all=[0,inner,...roads,gap-inner,gap]
      for(let i=1;i<all.length;i++)assert.ok(all[i]-all[i-1]>4,`${dir} ${t} ${all.map(x=>x.toFixed(1))}`)
      // The low platforms are at least 6 m wide.
      assert.ok(roads[1]-roads[0]>9.6&&roads[3]-roads[2]>9.6,`${t} ${roads}`)
    }
    // The main roads run on without a step to the four-track line.
    for(const down of [true,false])for(let t=-300,last;t<=900;t+=4){
      const x=suwonMain(c,st,st.d+t*dir,down)
      if(last!==undefined)assert.ok(Math.abs(x-last)<1.5,`${dir} ${down} ${t}`)
      last=x
    }
    let own=0
    for(const row of yards){
      const here=c.frame(st.d)
      if(Math.hypot(row[0]-here.x,row[1]-here.z)>900)continue
      const moved=wideRow(c,row)
      if(!moved?.own)continue
      own++
      assert.ok(Math.hypot(moved.row[0]-row[0],moved.row[1]-row[1])<4)
    }
    assert.ok(own>100)
  }
})

test('The low platforms stand beside their own stations',()=>{
  for(const dir of [1,-1]){
    const c=course('K1S',dir),spans=[]
    const b={course:c,kit:{has:()=>false},coord:()=>({x:0,y:0,z:0,dx:1,dz:0}),place(){},box(){},face(){},pole(){},rod(){},
      sweep:(key,a,z)=>{if(key==='paving-open')spans.push([a,z])}}
    const seen=new Set()
    // Built in sections like the scene.
    for(let a=0;a<c.length;a+=240)wideYards(b,a,Math.min(c.length,a+240))
    for(const [a,z] of spans){
      const st=c.stations.find(s=>a>=s.d-220&&z<=s.d+220)
      assert.ok(st,`${dir} ${a}-${z}`)
      seen.add(st.stop.code)
    }
    assert.deepEqual([...seen].sort(),['P155','P160','P163','P165','P166','P169'])
  }
})

test('Byeongjeom has the two main roads between its islands',()=>{
  for(const dir of [1,-1]){
    const c=course('K1S',dir),st=c.stations.find(s=>s.stop.code==='P157')
    for(let t=-100;t<=100;t+=20){
      const d=st.d+t*dir,gap=gapAt(c,d),inner=sidingAt(c,d)
      assert.ok(Math.abs(gap-37.1)<.05,`${gap}`)
      const all=[0,inner,...[1,2].map(n=>wideRoad(c,st,d,n)).sort((a,b)=>a-b),gap-inner,gap]
      for(let i=1;i<all.length;i++)assert.ok(all[i]-all[i-1]>4,`${dir} ${t} ${all.map(x=>x.toFixed(1))}`)
    }
  }
})

test('Four stations south of Osan have two low islands between the high ones',()=>{
  const yards=Object.values(JSON.parse(gunzipSync(readFileSync('public/data/seoul-yards.bin')))).flat()
  for(const dir of [1,-1]){
    const c=course('K1S',dir)
    for(const code of ['P160','P163','P165','P166']){
      const st=c.stations.find(s=>s.stop.code===code),list=aprons(c,st),here=c.frame(st.d)
      assert.equal(list.length,2)
      for(let t=-100;t<=100;t+=20){
        const d=st.d+t*dir,gap=gapAt(c,d),inner=sidingAt(c,d)
        assert.ok(inner>7.6&&gap-2*inner>4.2,`${code} ${dir} ${t} ${inner} ${gap}`)
        // One high island is beside each Line 1 road, away from the other.
        assert.ok(list[0].right<0&&list[1].left>gap,`${code} ${dir}`)
        for(const a of list)assert.ok(a.right-a.left>5,`${code} ${dir} ${a.right-a.left}`)
      }
      let own=0
      for(const row of yards){
        if(Math.hypot(row[0]-here.x,row[1]-here.z)>400)continue
        const moved=wideRow(c,row)
        if(!moved?.own)continue
        own++
        // The most is north of Seojeongni, where the real roads close in sooner.
        assert.ok(Math.hypot(moved.row[0]-row[0],moved.row[1]-row[1])<5.5,`${code} ${dir}`)
        for(const i of [0,2]){
          const [x,z]=[moved.row[i],moved.row[i+1]]
          const t=((x-here.x)*here.dx+(z-here.z)*here.dz)*dir
          if(Math.abs(t)>90)continue
          const d=st.d+t*dir,p=c.frame(d),across=(z-p.z)*p.dx-(x-p.x)*p.dz
          for(const a of list)assert.ok(across<a.left-1.4||across>a.right+1.4,`${code} ${dir} ${t.toFixed(0)} ${across.toFixed(1)}`)
        }
      }
      assert.ok(own>20,`${code} ${own}`)
    }
  }
})

test('Hwaseo widens around the disused platform and joins its neighbours without a step',()=>{
  for(const dir of [1,-1]){
    const c=course('K1S',dir),st=c.stations.find(s=>s.stop.code==='P154')
    assert.ok(Math.abs(gapAt(c,st.d)-21.1)<.01)
    for(let t=-900,last;t<=900;t+=4){
      const gap=gapAt(c,st.d+t*dir)
      if(last!==undefined)assert.ok(Math.abs(gap-last)<.4,`${dir} ${t} ${last} ${gap}`)
      last=gap
    }
  }
})

test('Dujeong has three through roads between its islands',()=>{
  for(const dir of [1,-1]){
    const c=course('K1S',dir),st=c.stations.find(s=>s.stop.code==='P168')
    for(let t=-100;t<=100;t+=20){
      const d=st.d+t*dir,gap=gapAt(c,d),inner=sidingAt(c,d)
      const all=[0,inner,...[1,2,3].map(n=>wideRoad(c,st,d,n)).sort((a,b)=>a-b),gap-inner,gap]
      assert.ok(Math.abs(gap-40.7)<.01)
      for(let i=1;i<all.length;i++)assert.ok(all[i]-all[i-1]>3.6,`${dir} ${t} ${all.map(x=>x.toFixed(1))}`)
    }
    // No jump on the way back to the four-track line.
    for(let d=0,last;d<c.length;d+=4){
      const gap=gapAt(c,d)
      if(last!==undefined&&Math.abs(d-st.d)<900)assert.ok(Math.abs(gap-last)<1.3,`${dir} ${(d-st.d).toFixed(0)} ${last} ${gap}`)
      last=gap
    }
  }
})

test('The Dongincheon bridge carries the wires and its lift stands clear of the four tracks',()=>{
  const {from,to,left,right,soffit}=dongincheonBridge
  for(const dir of [1,-1]){
    const c=course('K1',dir),st=c.stations.find(s=>s.stop.code==='160'),half=gapAt(c,st.d)/2,siding=Math.abs(sidingAt(c,st.d))
    assert.equal(soffitAt(c,st.d+dir*(from+to)/2),soffit)
    assert.equal(soffitAt(c,st.d+dir*20),undefined)
    // It reaches over all four roads, and the shaft is in the island between two.
    const roads=[-half,siding-half,half-siding,half]
    assert.ok(left<-half-1.7&&right>half+1.7)
    for(const x of roads)assert.ok(Math.abs(x-dongincheonLift.x)>1.35+1.7,`${x}`)
  }
})
