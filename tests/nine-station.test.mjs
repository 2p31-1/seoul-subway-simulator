import {loopPlan} from '../src/scene/nine-loop.ts'
import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {carCentres} from '../src/scene/spare-cars.ts'

const near=(a,b)=>Math.abs(a-b)<.0001
function model(c,code){
  const st=c.stations.find(s=>s.stop.code===code)
  const station=new Station(c,{material:()=>({}),tile:{tile:1.27}},st,{},null,{})
  const boxes=[],profiles=[],faces=[],wraps=[]
  const b=station.batch
  b.add=()=>{}
  b.box=(k,d,x,y,w,h,l)=>boxes.push({k,d,x,y,w,h,l})
  b.pole=(k,d,x,y,r,h)=>b.box(k,d,x,y,r*2,h,r*2)
  b.sweep=(k,a,z,p)=>profiles.push({k,a,z,p})
  b.face=(k,d,x,y,w,h,yaw)=>faces.push({k,d,x,y,w,h,yaw})
  b.wrap=(k,d,x,y,r,h,yaw)=>wraps.push({k,d,x,y,r,h,yaw})
  station.platform()
  station.furniture()
  station.canopy()
  return {boxes,profiles,faces,wraps,st,labels:station.labels,aprons:station.aprons,f:station.floor}
}

for(const dir of [1,-1])for(const key of ['K9','K9X']){
  const {plan,tracks}=departure(db,key,dir===1?0:key==='K9'?37:36,dir)
  const c=new Course(plan.line,dir,tracks)
  test(`${key} ${dir} – door markings and suspended ceilings follow both express and local platforms`,()=>{
    // Gaehwa is outdoors. Gimpo Airport and Gayang have separate builders.
    for(const {stop:{code}} of c.stations){
      if(['901','902','907'].includes(code))continue
      const {st,boxes,profiles,faces,wraps,labels,aprons,f}=model(c,code)
      const paired=code==='905'||code==='920'
      // Two through tracks and a third one behind the Gaehwa-bound platform.
      const loop=loopPlan(c,st,gapAt(c,st.d))
      assert.equal(!!loop,code==='925'||code==='938')
      const count=paired?4:loop?3:2
      const marks=profiles.filter(p=>p.k==='bumps'&&p.z-p.a>1)
      const train=c.line.train
      // Gates for eight cars up to Sports Complex and for six beyond.
      const cars=carCentres(c,st)
      assert.equal(cars.length,+code<=930?8:6,code)
      const expected=count*train.doors.length*cars.length
      assert.equal(marks.length,expected,code)
      const edges=aprons.flatMap(({left,right,fence})=>[...(fence===-1?[]:[left+.73]),...(fence===1?[]:[right-.73])])
      assert.equal(edges.length,count)
      for(const car of cars)for(const dz of train.doors){
        const d=car-dz
        const row=marks.filter(m=>near((m.a+m.z)/2,d))
        for(const x of edges)assert.ok(row.some(m=>near(m.z-m.a,1.8)&&near((m.p[0][0]+m.p[1][0])/2,x)),code)
      }
      // Later stations have two square panels over every doorway.
      if(['931','932','934','936','938'].includes(code))for(const car of cars)for(const dz of train.doors)for(const x of edges){
        const pair=boxes.filter(o=>o.k==='strip'&&near(o.w,.59)&&Math.abs(o.x-x)<.2&&Math.abs(o.d-car+dz)<.8)
        assert.equal(pair.length,2,code)
        assert.ok(near(pair[0].d+pair[1].d,2*(car-dz))&&Math.abs(pair[0].d-pair[1].d)>.67,code)
      }
      const extra=sidingAt(c,st.d),gap=gapAt(c,st.d)
      const axes=extra?[0,extra,gap-extra,gap]:loop?[0,gap,loop.road]:[0,gap]
      if(loop)assert.ok(edges.some(x=>near(Math.abs(x-loop.road),st.edge+.73)),code)
      for(const o of boxes){
        assert.ok(o.w>0&&o.h>0&&o.l>0&&Number.isFinite(o.x+o.d+o.y))
        if(o.y-o.h/2>4.52||o.y+o.h/2<.45)continue
        for(const x of axes)assert.ok(Math.abs(o.x-x)-o.w/2>=train.width/2,
          `${code} ${o.k} at x=${o.x} overlaps track at ${x}`)
      }
      // Bands round the island columns point across to the express trains, away
      // from the third track, and to their own side of a paired platform.
      const bands=wraps.filter(o=>o.k===labels.nineGradeLeft||o.k===labels.nineGradeRight).filter(o=>o.k)
      assert.equal(bands.length>0,code==='920'||code==='925'||code==='938',code)
      for(const o of bands){
        const hand=(o.k===labels.nineGradeRight?1:-1)*(Math.abs(o.yaw)<.01?1:-1)*c.layoutSign(o.d)
        if(loop)assert.equal(hand,-Math.sign(loop.road-o.x),code)
        else{
          const guide=faces.filter(p=>p.k===labels.nineExpressPlatform||p.k===labels.nineFarExpressPlatform)
            .sort((p,q)=>Math.abs(p.x-o.x)-Math.abs(q.x-o.x))[0]
          assert.equal(hand,Math.sign(guide.x-o.x),code)
        }
      }
      const monitors=faces.filter(o=>o.k===labels.led)
      assert.ok(monitors.length>=6&&monitors.every(o=>o.y-o.h/2>f+2.1))
      assert.ok(faces.some(o=>near(o.w,1.6)&&near(o.h,.8)))
      assert.ok(faces.some(o=>o.k===labels.exit))
      if(paired){
        const order=[labels.nineLocalPlatform,labels.nineExpressPlatform,labels.nineFarExpressPlatform,labels.nineFarLocalPlatform]
        const signXs=order.map(label=>faces.find(o=>o.k===label)?.x)
        assert.ok(signXs.every((x,i)=>Number.isFinite(x)&&(!i||x>signXs[i-1])))
        assert.ok(monitors.every(o=>Math.abs(o.x-st.edge*st.side)<2))
      }
    }
  })
}

test('line 9 distinguishes recessed door pairs, linear lights and square ceiling panels',()=>{
  const {plan,tracks}=departure(db,'K9',0,1)
  const c=new Course(plan.line,1,tracks)
  const first=model(c,'916'),second=model(c,'929'),third=model(c,'933')
  const fixtures=m=>m.boxes.filter(o=>o.k==='lamp'&&o.y>m.f+3&&o.l>.2)
  assert.equal(fixtures(first).length,128)
  assert.equal(fixtures(second).length,64)
  assert.equal(fixtures(third).length,0)
  assert.ok(third.boxes.some(o=>o.k==='strip'&&near(o.w,o.l)&&o.w>.55))
  assert.ok(first.profiles.some(o=>o.k==='light'&&o.p[0][1]>first.f+3&&o.p.length===2))
  assert.ok(second.profiles.some(o=>o.k==='strip'&&near(Math.abs(o.p[0][0]-o.p[1][0]),.17)))
})
