import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {crossingPose,gyeongwonCrossings,gyeongwonCuts,gyeongwonRiver,updateGyeongwonCrossings} from '../src/scene/gyeongwon-river.ts'
import {gyeongwonOverpass,gyeongwonRoads,seobinggoRoadCut} from '../src/scene/gyeongwon-road.ts'
import {bundangCutDepth,gyeongwonCutting,gyeongwonExtra,gyeongwonMapped} from '../src/scene/gyeongwon-yard.ts'
import {gyeongwonAccess} from '../src/scene/gyeongwon-station.ts'
import {gyeongwonVerge} from '../src/scene/gyeongwon-verge.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {Clearance} from '../src/scene/clearance.ts'
import {openStation,belowConcourse} from '../src/scene/openStation.ts'

const close=(a,b,t=.001)=>assert.ok(Math.abs(a-b)<t,a+' vs '+b)
const kit={material:name=>({name}),has:name=>name==='ballast'||name==='blade'}
const courses=[1,-1].map(dir=>{
  const {plan,tracks}=departure(db,'Kc',dir===1?24:30,dir)
  return new Course(plan.line,dir,tracks)
})
const station=(c,code)=>c.stations.find(s=>s.stop.code===code)

for(const c of courses){
  test('The lower road stays continuous at Hannam’s east end, direction '+c.dir,()=>{
    const roads=gyeongwonRoads({'11,16':[
      [2744.8,4053.8,2779.3,4036.7,17,0,5,0,0,1250],
      [2779.3,4036.7,2814,4018.6,17,0,5,0,0,1250]
    ]})['11,16']
    assert.deepEqual(roads[0].slice(2,4),roads[1].slice(0,2))
    const mask=new Clearance(c)
    for(const [x,z,u,v,w] of roads){
      const roof=mask.floor((x+u)/2,(z+v)/2,w,Math.hypot(u-x,v-z),-Math.atan2(u-x,v-z))
      assert.equal(roof,-Infinity)
    }
  })
  test('Ichon to Hannam both running lines remain on the ground, direction '+c.dir,()=>{
    // Even a coarse DEM cell containing the river instead of the land
    // must not open a void beneath the track.
    const land=new SeoulLand({},c,{},{}),start=station(c,'K111'),end=station(c,'K113')
    land.raw=()=>5
    land.water=()=>false
    land.shapeTerrain()
    for(let d=Math.min(start.d,end.d);d<Math.max(start.d,end.d);d+=4){
      for(const q of [0,gapAt(c,d)]){
        const p=c.place(d,q),drop=p.y-land.ground(p.x,p.z)
        assert.ok(drop>.28&&drop<1.58,[d,q,drop].join(' '))
      }
    }
  })
  test('Church and pitch appear once across the adjoining track tiles, direction '+c.dir,()=>{
    const st=station(c,'K112')
    const b=new Batch(c,{...kit,has:k=>k!=='Seoul road vehicles'})
    let hall=0,pitch=0,shrubs=0
    b.add=(_shape,key,matrix)=>{
      const e=matrix.elements
      assert.ok(e.every(Number.isFinite))
      if(key==='Seoul foliage')shrubs++
      if(e[12]===287&&e[14]===5157&&e[5]>15)hall++
      if(e[12]===552.64&&e[14]===5239.1&&e[0]>36)pitch++
    }
    for(let i=-12;i<12;i++){
      const a=st.d+i*60
      gyeongwonVerge(b,a,a+60)
    }
    assert.equal(hall,1)
    assert.equal(pitch,1)
    assert.ok(shrubs>70)
  })
  test('Gyeongwon main pair stays inside Seobinggo and shares Wangsimni island, direction '+c.dir,()=>{
    const s=station(c,'K112'),w=station(c,'K116')
    assert.equal(s.side,-1)
    assert.equal(s.siding,'inner')
    assert.equal(w.side,1)
    assert.equal(w.siding,undefined)
    close(gapAt(c,s.d),4.44,.25)
    assert.ok(sidingAt(c,s.d)< -10)
    close(gapAt(c,w.d),12.71,.45)
    for(const code of ['K111','K112','K113','K114','K115','K116']){
      const stop=station(c,code)
      // The sign at Ichon gives 1 to the trains for Munsan.
      assert.equal(stop.platform,c.dir===1===(code!=='K111')?'1':'2')
      assert.ok(c.frame(stop.d).y<23)
      assert.ok(!c.tunnel(stop.d))
    }
    const a=station(c,'K110').d,z=w.d
    for(let d=Math.min(a,z);d<Math.max(a,z);d+=2)assert.ok(Math.abs(c.grade(d))<.0301)
  })
  test('The photographed hall ends and sidings leave the running envelopes clear, direction '+c.dir,()=>{
    const seob=station(c,'K112'),wang=station(c,'K116')
    assert.equal(gyeongwonExtra(c,seob.d).length,3)
    assert.equal(gyeongwonExtra(c,wang.d).length,5)
    assert.equal(gyeongwonExtra(c,station(c,'K114').d).length,0)
    assert.ok(gyeongwonMapped(c,907,5171))
    assert.ok(!gyeongwonMapped(c,907,5080))
    assert.ok(gyeongwonMapped(c,5367,514))
    assert.ok(belowConcourse(station(c,'K111')))
    assert.ok(belowConcourse(station(c,'K113')))
    close(gyeongwonAccess(c,seob),seob.d+88*c.dir)
    const eung=station(c,'K115')
    close(gyeongwonAccess(c,eung),eung.d+78*c.dir)
    for(const st of [station(c,'K111'),seob,station(c,'K113'),eung,wang]){
      const gap=gapAt(c,st.d),w=st.width
      const aprons=st.side===1?[{left:1.66,right:gap-1.66,fence:0}]:[
        {left:-1.66-w,right:-1.66,fence:-1},{left:gap+1.66,right:gap+1.66+w,fence:1}]
      const batch=new Batch(c,{has:()=>false})
      let measured=0
      const box=(key,d,x,y,width,height,length)=>{
        assert.ok(Number.isFinite(d+x+y+width+height+length))
        if(y-height/2>4.42||y+height/2<.24)return
        const roads=[0,gapAt(c,d),...gyeongwonExtra(c,d)]
        const side=sidingAt(c,d)
        if(side)roads.push(side,roads[1]-side)
        for(const q of roads){
          assert.ok(Math.abs(x-q)-width*.5>=1.55,
            [st.stop.name,key,(d-st.d)*c.dir,x,y,width,height,q].join(' '))
        }
        measured++
      }
      batch.add=(_shape,_key,matrix)=>assert.ok(matrix.elements.every(Number.isFinite))
      batch.box=box
      batch.pole=(key,d,x,y,r,h)=>box(key,d,x,y,r*2,h,r*2)
      openStation(batch,st,aprons,{korail:true,ads:[],nameFor:()=>''},1.14,gap,()=>{})
      assert.ok(measured>20)
    }
  })
  test('Bundang approach rises out of its own cut below 30 per mille, direction '+c.dir,()=>{
    const st=station(c,'K116'),nodes=new Map()
    gyeongwonCutting(c,nodes)
    assert.ok(nodes.size>30)
    close(bundangCutDepth(-620),7.9)
    close(bundangCutDepth(-260),0)
    const rail=t=>c.frame(st.d+t*c.dir).y-bundangCutDepth(t)
    for(let t=-620;t< -260;t++)assert.ok(Math.abs(rail(t+1)-rail(t))<.0301)
  })
  test('public and service crossings span all railheads at the OSM road, direction '+c.dir,()=>{
    const rows=gyeongwonCrossings(c)
    assert.equal(rows.length,4)
    assert.equal(gyeongwonCuts(c).length,8)
    const expected=[[-1524.4,4540],[-543.57,4794.68],[1393.14,5127.28],[470.3,5166.9]]
    for(const [index,r] of rows.entries()){
      const p=c.place(r.d,r.service?(c.dir===1?4.20:0):gapAt(c,r.d)/2)
      const [x,z]=expected[index]
      assert.ok(Math.hypot(p.x-x,p.z-z)<1.4,r.name)
      const b=new Batch(c,kit)
      gyeongwonRiver(b,r.d-30,r.d+30)
      b.finish()
      const lamp=b.group.children.find(m=>m.geometry.type==='CylinderGeometry'&&m.material.name==='light')
      assert.ok(lamp)
      assert.equal(lamp.count,4)
      const gates=b.group.children.find(m=>m.material.name==='paint'&&m.count>=30&&m.count<=60)
      assert.ok(gates)
      const sim={position:r.d,elapsed:0}
      updateGyeongwonCrossings(b,sim)
      const matrix=new T.Matrix4(),color=new T.Color()
      const height=()=>{gates.getMatrixAt(gates.count-1,matrix);return matrix.elements[13]-p.y}
      const closed=height()
      assert.ok(closed>.6&&closed<1.3)
      lamp.getColorAt(0,color)
      assert.ok(color.r>1)
      sim.position+=c.halfTrain+100
      updateGyeongwonCrossings(b,sim)
      assert.ok(height()>closed+4.5)
      lamp.getColorAt(0,color)
      assert.ok(color.r<.2)
      sim.position=r.d
      updateGyeongwonCrossings(b,sim)
      close(height(),closed)
      b.dispose()
    }
  })
}

test('crossing geometry stays down until the rear has passed',()=>{
  for(let d=170;d>=-82;d--)close(crossingPose(d,80,0).angle,0)
  assert.ok(crossingPose(400,80,0).angle>1.4)
  assert.equal(crossingPose(-145,80,0).blink,-1)
  assert.notEqual(crossingPose(100,80,0).blink,crossingPose(100,80,.5).blink)
  assert.deepEqual(gyeongwonCrossings({line:{code:'K1'}}),[])
})

test('The two underpass masks leave solid ground between the portals',()=>{
  const nodes=new Map()
  seobinggoRoadCut(nodes)
  // Match the terrain triangles and the tunnelFrame fragment test.
  const cut=(x,z)=>{
    const i=Math.floor(x/32),j=Math.floor(z/32),u=x/32-i,v=z/32-j
    const weights=u+v<=1?[[i,j,1-u-v],[i+1,j,u],[i,j+1,v]]:
      [[i+1,j+1,u+v-1],[i+1,j,1-v],[i,j+1,1-u]]
    const value=(k,fallback)=>weights.reduce((sum,[a,b,w])=>sum+w*(nodes.get(a*65536+b)?.[k]??fallback),0)
    return value('inside',-10)>0&&Math.abs(value('x',0))<6.4
  }
  assert.ok(cut(1203,5092)&&cut(1253,5232))
  for(let x=1190;x<=1280;x++)for(let z=5120;z<5190;z++)
    assert.ok(!cut(x,z),'uncovered terrain at '+x+','+z)
})

test('Dongjak and Seobinggo bridge branches snap to neighbours and leave the shared street source alone',()=>{
  const original={'1,20':[[0,0,0,0,0,0]]}
  const roads=gyeongwonRoads(original)
  assert.deepEqual(original,{'1,20':[[0,0,0,0,0,0]]})
  const endpoints=new Map()
  for(const r of Object.values(roads).flat()){
    if(!r[5])continue
    assert.ok(gyeongwonOverpass(courses[0],r))
    assert.equal(gyeongwonOverpass({line:{code:'K1'}},r),false)
    const pts=endpoints.get(r[9])??new Map()
    for(const i of [0,2]){
      const k=r[i]+','+r[i+1]
      pts.set(k,(pts.get(k)??0)+1)
    }
    endpoints.set(r[9],pts)
  }
  assert.equal(endpoints.size,5)
  for(const pts of endpoints.values())assert.equal([...pts.values()].filter(n=>n===1).length,2)
  for(const id of endpoints.keys()){
    const rows=Object.values(roads).flat().filter(r=>r[9]===id).sort((a,b)=>a[10]-b[10])
    assert.ok(rows.some(r=>Math.abs(r[12])>5))
    for(let i=1;i<rows.length;i++)assert.equal(rows[i-1][13],rows[i][12])
  }
  const loop=Object.values(roads).flat().filter(r=>r[9]===247789680).sort((a,b)=>a[10]-b[10])
  assert.deepEqual(loop[0].slice(0,2),[5290,472])
  assert.deepEqual(loop.at(-1).slice(2,4),[5276,475])
  assert.ok(loop.every(r=>!r[5]))
})
