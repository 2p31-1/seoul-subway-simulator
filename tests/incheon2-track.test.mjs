import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {twinBores,inTwinBore} from '../src/scene/twin-bore.ts'
import {centreWalk,onPiers,slabLine,slabParapet,slabTrack} from '../src/scene/incheon2-track.ts'
import {gapAt} from '../src/scene/way.ts'

function course(line,dir=1){
  const {plan,tracks}=departure(db,line,dir===1?0:db[line].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
function record(c,draw){
  const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}}),boxes=[],sweeps=[],poles=[]
  b.box=(...a)=>boxes.push(a);b.sweep=(...a)=>sweeps.push(a);b.pole=(...a)=>poles.push(a);b.pipe=()=>{}
  draw(b)
  return {boxes,sweeps,poles}
}

test('only Incheon Line 2 runs on the jointed slab',()=>{
  assert.ok(slabLine(course('Kb')))
  for(const line of ['Ka','Ki','K9'])assert.ok(!slabLine(course(line)))
})

test('slab, conductor cover, walk and parapet leave the train its space, and joints match over streamed sections',()=>{
  for(const dir of [1,-1]){
    const c=course('Kb',dir),half=c.line.train.width/2
    const at=dir===1?7800:c.length-7800
    const gap=d=>gapAt(c,d)
    const draw=(a,z)=>record(c,b=>{
      slabTrack(b,a,z,()=>0,false,.75);slabTrack(b,a,z,gap,true,.75)
      centreWalk(b,a,z);slabParapet(b,a,z,-1,()=>0);slabParapet(b,a,z,1,gap)
    })
    const whole=draw(at-60,at+60)
    // Below the floor the body is narrower; the cover lies outside the bogie.
    for(const [,d,x,,r,h] of whole.poles){
      assert.ok(h<1.3)
      for(const axis of [0,gap(d)])assert.ok(Math.abs(x-axis)-r>half+.3)
    }
    // The loop rails stand upright on the walk between the roads.
    for(const [key,d,x,y,w,h] of whole.boxes)if(key==='steel'&&h>1)for(const axis of [0,gap(d)])assert.ok(Math.abs(x-axis)-w/2>half+.3&&y+h/2<1.5)
    for(const [key,a,,profile,color,,,shift] of whole.sweeps)for(const [x,y] of profile){
      const q=x+shift(a)
      for(const axis of [0,gap(a)])if(y>.2)assert.ok(Math.abs(q-axis)>half+.3,key+' '+color)
    }
    const joints=set=>set.boxes.filter(([key,,,,,,l])=>key==='rubber'&&l===.05).map(([,d,x])=>d.toFixed(3)+' '+x.toFixed(2)).sort()
    const split=[draw(at-60,at-13.7),draw(at-13.7,at+21.1),draw(at+21.1,at+60)]
    assert.deepEqual(split.flatMap(joints).sort(),joints(whole))
    assert.ok(joints(whole).length>40)
  }
})

test('the horseshoe bore lies between stations, away from platforms and portals, in the same places both ways',()=>{
  const [out,back]=[1,-1].map(dir=>course('Kb',dir))
  assert.equal(twinBores(course('Ka')).length,0)
  const spans=twinBores(out)
  assert.ok(spans.length>=18)
  for(const [a,z] of spans){
    for(let d=a;d<z;d+=5){
      assert.ok(out.tunnel(d))
      const s=out.nearest(d)
      assert.ok(Math.abs(s.d-d)>s.half+20,s.stop.name)
      assert.ok(gapAt(out,d)>3.5&&gapAt(out,d)<4.6,s.stop.name+' '+gapAt(out,d))
    }
  }
  assert.equal(twinBores(back).length,spans.length)
  const at=(c,p,q,t)=>{const [a,b]=[p,q].map(n=>c.stations.find(s=>s.stop.code===n).d);return a+(b-a)*t}
  for(const c of [out,back]){
    assert.ok(inTwinBore(c,at(c,'I210','I211',.4)))
    assert.ok(!inTwinBore(c,at(c,'I211','I212',.5)))
    assert.ok(!inTwinBore(c,at(c,'I225','I226',.3)))
  }
})

test('the Seohae Line runs in a vault from Sosa to Wonsi, clear of the open stretch and the platforms',()=>{
  const lists=[1,-1].map(dir=>{
    const c=course('Ki',dir),bores=twinBores(c)
    for(const [a,z] of bores)for(let d=a;d<z;d+=10){
      const s=c.nearest(d)
      assert.ok(c.tunnel(d)&&Math.abs(s.d-d)>s.half,s.stop.name)
      assert.ok(Math.abs(gapAt(c,d)-4.3)<.3)
    }
    const at=code=>c.stations.find(s=>s.stop.code===code)
    // The vault starts straight behind the platform at Sosa, not at Sinhyeon.
    const s=at('S16'),n=at('S17'),e=Math.sign(n.d-s.d)
    assert.ok(inTwinBore(c,s.d+e*(s.half+20)))
    assert.ok(!inTwinBore(c,at('S23').d+e*(45+60))&&!inTwinBore(c,(at('S20').d+at('S22').d)/2))
    return bores.length
  })
  assert.deepEqual(lists,[10,10])
})

test('the walk on piers with one long handrail covers the same stretch both ways and clears the trains',()=>{
  const spans=[1,-1].map(dir=>{
    const c=course('Kb',dir),half=c.line.train.width/2,on=[]
    for(let d=0;d<c.length;d+=20)if(onPiers(c,d))on.push(dir===1?d:c.length-d)
    const st=c.stations.find(s=>s.stop.code==='I208'),at=st.d-dir*300,gap=d=>gapAt(c,d)
    const {poles,boxes,sweeps}=record(c,b=>{centreWalk(b,at-20,at+20);slabParapet(b,at-20,at+20,-Math.sign(gap(at)),()=>0)})
    assert.ok(poles.length>10&&boxes.length>10)
    for(const [,d,x,,r] of poles){
      for(const axis of [0,gap(d)])assert.ok(Math.abs(x-axis)-r>half+.25)
      // On the side of the road towards Geomdan Oryu.
      assert.equal(Math.sign(x-gap(d)/2),dir*Math.sign(gap(d)))
    }
    for(const [key,a,,profile,color,,,shift] of sweeps)for(const [x,y] of profile)
      for(const axis of [0,gap(a)])if(y>.2)assert.ok(Math.abs(x+shift(a)-axis)>half+.25,key+' '+color)
    return [Math.min(...on),Math.max(...on)]
  })
  for(const i of [0,1])assert.ok(Math.abs(spans[0][i]-spans[1][i])<100)
  assert.ok(spans[0][1]-spans[0][0]>1500&&spans[0][1]-spans[0][0]<3500)
})
