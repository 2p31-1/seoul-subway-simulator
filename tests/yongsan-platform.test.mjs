import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {hanLayout,hanSiding} from '../src/scene/han.ts'
import {noryangjinAprons,openStation} from '../src/scene/openStation.ts'

function station(dir,name){
  const {plan,tracks}=departure(db,'K1',dir===1?0:db.K1.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.name===name),b=new Batch(c,{})
  const {gap,positions}=hanLayout(c,st.d),zero=positions[2]+dir*2.6
  const aprons=name==='용산'?[{left:st.edge,right:gap-st.edge,fence:0}]:noryangjinAprons(c,st)
  const boxes=[],sweeps=[]
  b.add=()=>{}
  b.box=(key,d,x,y,w,h,l,color,yaw=0)=>boxes.push({key,d,x,y,w,h,l,yaw,t:(d-st.d)*dir,u:(x-zero)*dir})
  b.sweep=(key,a,z,profile,color,tile,step,axis,lum,banked,width)=>sweeps.push({key,a,z,profile,axis,width})
  openStation(b,st,aprons,{korail:true,ads:[],nameFor:()=>''},c.line.train.floor-.026,gap,()=>{})
  return {c,st,boxes,sweeps}
}

test('Yongsan platform extensions follow both rails through the fan at their projected ends',()=>{
  for(const dir of [1,-1]){
    const {c,st,sweeps,boxes}=station(dir,'용산')
    const decks=sweeps.filter(s=>s.key==='cement'&&s.width)
    assert.equal(decks.length,12)
    const ends=[]
    for(const {a,z,axis,width} of decks){
      const [near,far]=[a,z].map(d=>(d-st.d)*dir).sort((a,b)=>Math.abs(a)-Math.abs(b))
      assert.ok(Math.abs(Math.abs(near)-103.5)<.001)
      ends.push(Math.round(far*10)/10)
      for(let i=0;i<=20;i++){
        const d=a+(z-a)*i/20
        const rails=[...hanLayout(c,d).positions,...hanSiding(c,d)]
        assert.ok(width(d)>4)
        for(const x of rails)assert.ok(Math.abs(x-axis(d))-width(d)/2>1.64)
      }
    }
    assert.deepEqual(ends.sort((a,b)=>a-b),
      [-217.1,-217.1,-216.9,-178.2,-174.8,-173.7,174.5,174.8,205.1,205.1,211.2,242.2])
    const treads=boxes.filter(b=>b.key==='rubber'&&b.w===1.13)
    assert.equal(treads.length,43*3)
    for(const {t,d,x,w} of treads){
      assert.ok(t>106.5&&t<124.3)
      for(const rail of [...hanLayout(c,d).positions,...hanSiding(c,d)])
        assert.ok(Math.abs(rail-x)-w/2>1.64)
    }
  }
})

test('Yongsan south tracks pass under the mall parking floors up to the mapped facade',()=>{
  for(const dir of [1,-1]){
    const {c,st,sweeps,boxes}=station(dir,'용산')
    const front=177.8
    const deck=boxes.find(b=>b.key==='cement'&&b.t>110&&b.w>110&&b.l>50)
    assert.ok(deck)
    assert.ok(Math.abs(deck.t+deck.l/2-front)<.01)
    assert.ok(deck.y-deck.h/2>6.7)
    const facade=boxes.filter(b=>Math.abs(b.t-front)<.01&&b.w>110&&b.h>1&&b.h<1.6)
    assert.equal(facade.length,4)
    assert.ok(boxes.some(b=>Math.abs(b.t+b.l/2-front)<.01&&b.w>110&&b.y>24&&b.h>10))
    assert.ok(!sweeps.some(s=>s.key==='glass'&&s.profile[0][1]>10&&
      Math.max((s.a-st.d)*dir,(s.z-st.d)*dir)>105))
    const piers=boxes.filter(b=>b.t>110&&b.y-b.h/2<0&&b.y+b.h/2>=7&&b.w>1)
    assert.ok(piers.length>=30)
    for(const {d,x,w,l} of piers)for(const at of [d-l/2,d,d+l/2]){
      for(const rail of [...hanLayout(c,at).positions,...hanSiding(c,at)])
        assert.ok(Math.abs(rail-x)-w/2>1.64)
    }
    // Droppers must meet the underside of the slab, with no free-standing
    // roof supports between the slab and the upper floors.
    const hangers=boxes.filter(b=>b.t>117&&b.w===.09&&b.l===.12&&Math.abs(b.y-b.h/2-6.32)<.01)
    assert.ok(hangers.length>=14)
    for(const b of hangers)assert.ok(Math.abs(b.y+b.h/2-(deck.y-deck.h/2))<.01)
  }
})

test('Yongsan rooftop courts stay on their two decks without overlapping',()=>{
  for(const dir of [1,-1]){
    const {boxes}=station(dir,'용산')
    const courts=boxes.filter(b=>b.key==='base'&&b.h===.16&&b.y>32&&b.w>15&&b.l>15)
    assert.equal(courts.filter(b=>b.y<40).length,5)
    assert.equal(courts.filter(b=>b.y>40).length,2)
    for(const [i,a] of courts.entries()){
      const south=a.y<40
      assert.ok(a.t-a.l/2>(south?80:0))
      assert.ok(a.t+a.l/2<(south?177.8:79.5))
      for(const b of courts.slice(i+1)){
        assert.ok(Math.abs(a.t-b.t)>(a.l+b.l)/2||Math.abs(a.x-b.x)>(a.w+b.w)/2)
      }
    }
  }
})

test('Noryangjin footbridge runs between the mapped landings with grounded supports and stairs',()=>{
  for(const dir of [1,-1]){
    const {c,boxes}=station(dir,'노량진')
    const deck=boxes.find(b=>b.key==='cement'&&b.w>110&&b.y>8)
    for(const [k,t,u] of [[-1,-95.67,-42.14],[1,-97.47,68.12]]){
      assert.ok(Math.abs(deck.t+k*deck.w/2*Math.sin(deck.yaw)-t)<.02)
      assert.ok(Math.abs(deck.u+k*deck.w/2*Math.cos(deck.yaw)-u)<.02)
    }
    const supports=boxes.filter(b=>b.key==='cement'&&b.w===.63&&b.l===.91)
    assert.equal(supports.length,7)
    const ground=d=>c.surfaceLevel(d)-c.frame(d).y
    for(const {d,y,h} of supports)assert.ok(y-h/2<ground(d))
    const steps=boxes.filter(b=>b.key==='cement'&&b.h===.32)
    for(const u of [-47.2,-38.67,61.3]){
      const landing=steps.find(b=>Math.abs(b.u-u)<.1&&Math.abs(b.y+b.h/2-ground(b.d))<.1)
      assert.ok(landing,'missing street landing at '+u)
    }
    for(const step of steps)for(const p of supports){
      assert.ok(Math.abs(step.t-p.t)>(step.l+p.l)/2||Math.abs(step.u-p.u)>(step.w+p.w)/2)
    }
  }
})
