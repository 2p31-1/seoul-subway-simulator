import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {viaduct} from '../src/scene/way.ts'
import {railBank,railDecks,railFoot,railViaduct} from '../src/scene/rail-ground.ts'
import {jungangViaduct} from '../src/scene/jungang.ts'
import {oksuOffset} from '../src/scene/oksu-bank.ts'
import {arexWest,arexWestCuts} from '../src/scene/arex-west.ts'
import {platformEnd} from '../src/scene/turnout.ts'

function course(key,dir,start=dir===1?0:db[key].stops.length-1){
  const {tracks,plan}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}

class Probe extends Batch{
  boxes=[]
  sweeps=[]
  constructor(c){super(c,{has:()=>true})}
  add(){}
  place(){}
  rod(){}
  box(key,d,x,y,w,h,l){this.boxes.push({key,d,x,foot:y-h/2,top:y+h/2,w,h,l})}
  pole(key,d,x,y,r,h){this.box(key,d,x,y,2*r,h,2*r)}
  sweep(key,a,z,profile,color,tile,step,axis,lum,bank,stretch,origin,height){
    this.sweeps.push({key,a,z,profile,axis,stretch,height})
  }
  get columns(){return this.boxes.filter(o=>o.key==='column'&&o.top< -1.9)}
}

const tag=(c,d)=>railDecks(c).some(p=>d>=p.a&&d<p.z)
for(const dir of [1,-1]){
  test('Ansan embankment and Banwol viaduct stay on opposite sides of their abutments '+dir,()=>{
    const c=course('K4',dir)
    const at=(name,offset)=>c.stations.find(s=>s.stop.name===name).d+dir*offset
    // OSM 58548721 embankment=yes, 226702969 bridge=viaduct.
    const ground=at('중앙',-710),bridge=at('반월',890)
    assert.ok(!tag(c,ground))
    assert.ok(tag(c,bridge))
    const bank=new Probe(c),deck=new Probe(c)
    vergeLand.set(c,{ground:()=>3,plantingClear:()=>false})
    viaduct(bank,ground-30,ground+30)
    viaduct(deck,bridge-30,bridge+30)
    assert.equal(bank.columns.length,0)
    assert.equal(bank.sweeps.filter(q=>q.key==='rail-bank'&&q.height).length,2)
    assert.ok(deck.columns.length>=2)
    for(const col of deck.columns){
      assert.ok(c.frame(col.d).y+col.foot<3)
      assert.ok(deck.boxes.some(q=>q.d===col.d&&q.key==='cement'&&q.foot<=col.top&&q.top>=-1.56))
    }
  })
  test('The outer toe follows its own terrain triangle on both sides '+dir,()=>{
    const c=course('K4',dir),d=c.stations.find(s=>s.stop.name==='한대앞').d+300*dir
    const p=c.frame(d),b=new Probe(c)
    const ground=(x,z)=>p.y-42+.24*((z-p.z)*p.dx-(x-p.x)*p.dz)
    vergeLand.set(c,{ground})
    railBank(b,d-12,d+12,()=>0,()=>6)
    let count=0
    for(const q of b.sweeps.filter(q=>q.height)){
      const [x,y]=q.profile.find(([,y])=>y===-30)
      const at=q.axis(d)+x*(q.stretch?.(d)??1)
      const point=b.coord(d,at,q.height(d,x,y))
      assert.ok(Math.abs(point.y-ground(point.x,point.z)+.8)<.001)
      count++
    }
    assert.equal(count,2)
  })
  test('Suburban gravel joins the lower grassy slope before it meets the valley floor '+dir,()=>{
    const c=course('Kh',dir),d=c.stations.find(s=>s.stop.name==='신둔도예촌').d-dir*520
    const b=new Probe(c),ground=c.frame(d).y-40
    vergeLand.set(c,{ground:()=>ground,plantingClear:()=>false})
    viaduct(b,d-4,d+4)
    const slopes=b.sweeps.filter(q=>q.key==='rail-bank')
    assert.equal(slopes.length,2)
    for(const slope of slopes){
      const [x,y]=slope.profile.reduce((a,p)=>a[1]<p[1]?a:p)
      const foot=b.coord(d,slope.axis(d)+x*slope.stretch(d),slope.height(d,x,y))
      assert.ok(Math.abs(foot.y-ground+.8)<.001)
      assert.ok(b.sweeps.some(q=>q.key==='stone'&&q.profile.some(([u,v])=>
        Math.abs((q.axis?.(d)??0)+u-slope.axis(d))<.001&&
        slope.profile.some(([r,h])=>r===0&&v===h))))
    }
  })
  test('Jungang columns reach the valley floor below the interpolated station levels '+dir,()=>{
    const c=course('Kc',dir),d=c.stations.find(s=>s.stop.code==='K133').d+dir*720
    const b=new Probe(c)
    vergeLand.set(c,{ground:()=>12})
    assert.ok(jungangViaduct(b,d-40,d+40))
    assert.ok(b.columns.length>=2)
    for(const col of b.columns)assert.ok(c.frame(col.d).y+col.foot<12)
    const deck=railDecks(c).find(q=>d>=q.a&&d<q.z)
    assert.ok(deck.span>0)
    const head=new Probe(c)
    assert.ok(jungangViaduct(head,deck.a,deck.a+3))
    assert.equal(head.columns.length,0)
    assert.equal(head.boxes.filter(q=>q.d===deck.a&&q.key==='cement').length,3)
    assert.ok(!jungangViaduct(head,deck.a-3,deck.a))
  })
  test('Uijeongbu leaves the viaduct at the depot crossover '+dir,()=>{
    const c=course('KjD',dir),last=c.stations.find(s=>s.stop.name==='차량기지임시승강장')
    const [deck]=railDecks(c)
    const joint=dir===1?deck.z:deck.a
    assert.ok(Math.abs(joint-last.d)>310&&Math.abs(joint-last.d)<355)
    const approach=new Probe(c),yard=new Probe(c)
    const outside=last.d-dir*430,inside=last.d-dir*160
    vergeLand.set(c,{ground:()=>25})
    viaduct(approach,outside-25,outside+25)
    viaduct(yard,inside-25,inside+25)
    assert.equal(yard.columns.length,0)
    assert.ok(yard.sweeps.some(q=>q.key==='rail-bank'))
    assert.ok(approach.columns.length>=2)
    for(const col of approach.columns)assert.ok(c.frame(col.d).y+col.foot<25)
  })
  test('Hannam shoulder and Oksu bridge leave the riverside path open '+dir,()=>{
    const c=course('Kc',dir),st=c.stations.find(s=>s.stop.code==='K113')
    const oksu=c.stations.find(s=>s.stop.code==='K114')
    vergeLand.set(c,{ground:()=>7.5,plantingClear:()=>false})
    for(let t=111;t<440;t+=2){
      const d=st.d+dir*t,b=new Probe(c)
      viaduct(b,d-.9,d+.9)
      const wall=b.sweeps.find(q=>q.key==='cement'&&q.height)
      assert.ok(wall)
      const edge=b.coord(d,wall.axis(d)+dir*.1,0)
      assert.ok(oksuOffset(edge.x,edge.z)<-3.8,'retaining wall '+t)
      const bank=b.sweeps.find(q=>q.key==='rail-bank'&&q.profile.some(([x])=>x*dir>0))
      const near=b.coord(d,bank.axis(d)+dir*7.5*bank.stretch(d),0)
      assert.ok(oksuOffset(near.x,near.z)<-3.8,'slope '+t)
    }
    for(const t of [-140,154]){
      const d=oksu.d+t*dir,b=new Probe(c)
      viaduct(b,d-18,d+18)
      assert.ok(b.columns.length)
      for(const col of b.columns){
        const p=b.coord(col.d,col.x,col.foot)
        assert.ok(oksuOffset(p.x,p.z)<-6)
      }
    }
  })
  test('Suin–Bundang shares the same earthwork and bridge through Ansan '+dir,()=>{
    const c=course('Kd',dir),st=c.stations.find(s=>s.stop.name==='한대앞')
    const d=st.d+dir*180,b=new Probe(c)
    viaduct(b,d-8,d+8)
    assert.ok(b.sweeps.some(q=>q.key==='rail-bank'))
    assert.ok(tag(c,c.stations.find(s=>s.stop.name==='고잔').d))
  })
  test('Dedicated U-Line, Jungang and Susaek supports straddle a road below '+dir,()=>{
    for(const [key,name,offset] of [['Kj','어룡',240],['Kc','아신',720],['Ke','디지털미디어시티',3100]]){
      const c=course(key,dir),d=c.stations.find(s=>s.stop.name===name).d+dir*offset
      const b=new Probe(c),p=c.frame(d)
      const clear=(x,z,r)=>Math.abs((z-p.z)*p.dx-(x-p.x)*p.dz)>12+r
      vergeLand.set(c,{ground:()=>-4,railPierClear:clear})
      for(const [a,z] of [[d-45,d],[d,d+45]])viaduct(b,a,z)
      assert.ok(b.columns.length>=2,key)
      const seen=new Set()
      for(const col of b.columns){
        const q=b.coord(col.d,col.x,col.foot)
        assert.ok(clear(q.x,q.z,Math.hypot(col.w,col.l)/2),key)
        assert.ok(q.y< -4)
        const id=[col.d,col.x].join()
        assert.ok(!seen.has(id))
        seen.add(id)
      }
    }
  })
  test('Short formations at Guri and Susaek remain between the mapped bridges '+dir,()=>{
    const guri=course('Kc',dir),at=guri.stations.find(s=>s.stop.code==='K123').d
    assert.ok(tag(guri,at-245*dir))
    assert.ok(!tag(guri,at-215*dir))
    assert.ok(tag(guri,at-182*dir))
    const c=course('Ke',dir),b=new Probe(c)
    const dmc=c.stations[c.travelIndex(3)].d,magok=c.stations[c.travelIndex(4)].d
    const d=dmc+(magok-dmc)*3124/8546
    const cuts=arexWestCuts(c).sort((x,y)=>x-y)
    const a=cuts.findLast(s=>s<d),z=cuts.find(s=>s>d)
    assert.ok(z-a>25&&z-a<29)
    assert.ok(arexWest(b,a,z))
    assert.equal(b.columns.length,0)
    assert.ok(b.boxes.some(q=>q.key==='cement'&&q.w===.42&&q.foot< -2))
  })
  test('Line 2 bridge can wrap the chosen origin without extending over the rest of the loop '+dir,()=>{
    const start=db.K2.stops.findIndex(([,name])=>name==='구의')
    const c=course('K2',dir,start)
    assert.ok(tag(c,150))
    assert.ok(tag(c,c.length-150))
    assert.ok(!tag(c,c.stations.find(s=>s.stop.name==='강남').d))
  })
  test('Line 2 piers meet the concourse floor and the slab outside it '+dir,()=>{
    const c=course('K2',dir,0)
    vergeLand.set(c,{ground:()=>3})
    for(const name of ['뚝섬','성수','구의','강변','잠실나루']){
      const st=c.stations.find(s=>s.stop.name===name)
      assert.ok(tag(c,st.d),name)
      const a=platformEnd(c,st,-1),z=platformEnd(c,st,1),b=new Probe(c)
      for(const [u,v] of [[a,st.d],[st.d,z]])railViaduct(b,u,v,()=>0,()=>4.2,false,st)
      const heads=b.boxes.filter(q=>q.key==='cement'&&q.w>10&&q.h>.8)
      assert.ok(heads.some(q=>Math.abs(q.top+4.9)<.01),name)
      assert.ok(heads.some(q=>Math.abs(q.top+1.53)<.01),name)
      for(const q of heads){
        const col=b.columns.find(o=>o.d===q.d)
        assert.ok(col&&col.top>=q.foot&&c.frame(col.d).y+col.foot<3,name)
      }
    }
  })
  test('The two Seongsu branch approaches reach their own end of the elevated station '+dir,()=>{
    const c=course('K2S',dir),st=c.stations.find(s=>s.stop.name==='성수')
    assert.ok(tag(c,st.d+dir*125))
    assert.ok(tag(c,st.d-dir*40))
    const b=new Probe(c)
    railViaduct(b,st.d-st.half,st.d+st.half,()=>0,()=>5,false,st)
    assert.ok(b.columns.length>=2)
    assert.equal(b.boxes.filter(q=>q.l===1.1).length,0)
  })
}

test('Portal posts avoid a parallel road and have one owner at the stream seam',()=>{
  const c=course('Kk',1)
  const d=c.length/Math.round(c.length/27)*100.5,p=c.frame(d)
  const across=(x,z)=>(z-p.z)*p.dx-(x-p.x)*p.dz
  const clear=(x,z,r)=>Math.abs(across(x,z))>=8+r
  vergeLand.set(c,{ground:()=>0,railPierClear:clear})
  const b=new Probe(c)
  for(const [a,z] of [[d-13,d],[d,d+13]])railViaduct(b,a,z,()=>-2,()=>2)
  assert.equal(b.columns.length,2)
  for(const col of b.columns){
    const q=b.coord(col.d,col.x,col.foot)
    assert.ok(clear(q.x,q.z,1.56))
    assert.ok(q.y<0)
    const head=b.boxes.find(q=>q.d===col.d&&q.key==='cement'&&q.w>20&&q.h>.5)
    assert.ok(head.h>1&&head.foot<col.top)
    assert.ok(c.frame(col.d).y+head.foot>=4.8)
  }
  assert.equal(new Set(b.columns.map(q=>q.x)).size,2)
})

test('Short underpasses leave the opening between the two abutments clear',()=>{
  const c=course('K4',1)
  const {a,z}=railDecks(c).find(q=>q.z-q.a<18)
  const b=new Probe(c)
  railViaduct(b,a,z,()=>0,()=>5)
  assert.equal(b.columns.length,0)
  // Blocks inside the slab only cast its shadow.
  const inside=b.boxes.filter(q=>q.foot>-1.56&&q.top< -1.18)
  assert.ok(inside.length)
  assert.deepEqual(b.boxes.filter(q=>!inside.includes(q)).map(q=>q.d),[a,z])
})

test('The widened Hanyang station formation stops before the road on the east side',()=>{
  const c=course('K4',1),d=c.stations.find(s=>s.stop.name==='한대앞').d
  const b=new Probe(c)
  railBank(b,d-105,d+105,()=>-4.05,()=>28.32+4.05)
  const road=b.sweeps.find(q=>q.key==='rail-bank'&&q.axis(d)>0)
  for(const at of [d-105,d,d+105]){
    const p=b.coord(at,road.axis(at)+12*road.stretch(at),-10.4)
    assert.ok((p.x+10994.8)*.787-(p.z-28443.85)*.617<36.61)
  }
})

test('A missing terrain object leaves the caller’s model depth intact',()=>{
  assert.equal(railFoot({},0,0,-16),-16)
})

for(const dir of [1,-1])test('Gyeongchun and Gyeongui viaducts between stations stand on piers '+dir,()=>{
  const sites=[['Kf','갈매',700],['Kf','별내',160],['Kf','금곡',3300],['Kf','백양리',-900],['Kf','백양리',700],['Kf','남춘천',-2000],['Kf','남춘천',700],
    ['Kc','금촌',-1500],['Kc','금촌',600],['KcS','금촌',600],['Kc','신원',380],['Kc','팔당',2500]]
  for(const [key,name,offset] of sites){
    const c=course(key,dir),d=c.stations.find(s=>s.stop.name===name).d+dir*offset
    vergeLand.set(c,{ground:()=>c.frame(d).y-9,plantingClear:()=>false})
    const b=new Probe(c)
    viaduct(b,d-30,d+30)
    // Paldang to Ungilsan is the control: an open bank in the photographs.
    if(name==='팔당'){assert.equal(b.columns.length,0,name);continue}
    assert.ok(tag(c,d),`${key} ${name} ${offset}`)
    assert.ok(b.columns.length>=2,`${key} ${name} ${offset}`)
    assert.equal(b.sweeps.filter(q=>q.key==='rail-bank').length,0)
  }
  // The steel truss at Gangchon spans the whole gap.
  const c=course('Kf',dir),d=c.stations.find(s=>s.stop.name==='강촌').d-dir*395
  const b=new Probe(c)
  vergeLand.set(c,{ground:()=>c.frame(d).y-9,plantingClear:()=>false})
  viaduct(b,d-40,d+40)
  assert.ok(tag(c,d));assert.equal(b.columns.length,0)
})
