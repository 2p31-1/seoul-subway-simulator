import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {hanLayout} from '../src/scene/han.ts'
import {overhead,support,supports} from '../src/scene/catenary.ts'
import {supportType} from '../src/scene/catenary-types.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

function route(code,dir){
  const {tracks,plan}=departure(db,code,0,dir)
  return new Course(plan.line,dir,tracks)
}
function installation(c,d,rails){
  const boxes=[],rods=[],posts=[]
  const b={course:c,coord:(u,x,y)=>[u,x,y],
    box:(key,u,x,y,w,h)=>boxes.push({key,u,x,y,w,h}),
    rod:(_,a,z)=>rods.push({a,z}),
    place:(_,key,u,x,y,w,h)=>{if(h>5)posts.push({key,u,x,y,w,h})}}
  support(b,d,rails,Math.min(...rails)-2.64,Math.max(...rails)+2.64)
  for(const axis of rails){
    const p=overhead(c,d,axis)
    for(const [x,y] of [[p.x,p.y+.013],[p.x,p.top],[p.feed,p.height]]){
      assert.ok(boxes.some(q=>q.u===d&&q.w<.15&&Math.abs(q.x-x)<=q.w/2&&Math.abs(q.y-y)<=q.h/2),
        c.line.code+' missing wire fitting at '+[d,x,y].join('/'))
    }
  }
  return {boxes,rods,posts}
}

for(const dir of [1,-1]){
  test('separate portal pairs and steel feeder frames south of the Han, direction '+dir,()=>{
    const c=route('K1',dir),h=c.track.han
    const from=h.south+dir*45,to=h.south+dir*250
    let count=0
    supports(Math.min(from,to),Math.max(from,to),d=>{
      const {positions:axes}=hanLayout(c,d)
      assert.equal(supportType(c,d),'han-bank')
      const {boxes,rods}=installation(c,d,axes)
      const feet=boxes.filter(q=>q.key==='cement')
      assert.equal(feet.length,6)
      for(const q of feet)assert.ok(axes.every(x=>Math.abs(q.x-x)-q.w/2>=2))
      assert.ok(boxes.every(q=>q.w<13))
      const center=(axes[2]+axes[3])/2
      assert.ok(boxes.some(q=>q.y>6&&q.y<7&&Math.abs(q.x-center)<.01))
      assert.ok(rods.some(q=>q.a[2]>8&&q.a[1]<center&&q.z[1]>center))
      count++
    })
    assert.ok(count>=6)
    assert.equal(supportType(c,h.south-dir*90),'low')
    assert.equal(supportType(c,h.noryangjin),'low')
  })

  test('open-line support families follow the physical corridor, direction '+dir,()=>{
    for(const [code,station,type] of [
      ['K1','소사','gyeongin'],['K1','의정부','lattice'],['K1','방학','concrete'],
      ['K1S','군포','crossbeam'],['K1S','오산','concrete'],['Ke','계양','airport'],
      ['K2','성수','urban'],['K4','상록수','concrete'],['Kh','이천','tube'],
      ['Kc','파주','tube'],['Kc','양정','crossbeam'],['Kc','금릉','tube'],['Kc','오빈','tube']
    ]){
      const c=route(code,dir),s=c.stations.find(t=>t.stop.name===station)
      const d=Math.round((s.d+dir*283-2)/30)*30+2
      assert.ok(!c.tunnel(d),station)
      assert.equal(supportType(c,d),type,station)
      const gap=gapAt(c,d),off=sidingAt(c,d)
      const axes=off?[0,off,gap-off,gap]:[0,gap]
      const {rods,posts}=installation(c,d,axes)
      if(type==='crossbeam')assert.ok(rods.some(q=>q.a[2]>8&&q.z[2]>8))
      if(type==='gyeongin')assert.ok(rods.every(q=>q.a[2]<8&&q.z[2]<8))
      if(type==='tube'||type==='airport')assert.equal(posts.length,2)
    }
  })
}

for(const dir of [1,-1])test('Jungang line stations carry the wires on one tube between tall columns, direction '+dir,()=>{
  const c=route('Kc',dir)
  for(const name of ['양수','원덕','용문']){
    const s=c.stations.find(t=>t.stop.name===name),d=Math.round((s.d-2)/30)*30+2
    const gap=gapAt(c,d),off=sidingAt(c,d),axes=off?[0,off,gap-off,gap]:[0,gap]
    const {rods,posts}=installation(c,d,axes)
    assert.ok(posts.length>=2,name)
    assert.ok(posts.every(q=>axes.every(x=>Math.abs(q.x-x)>2)),name)
    const beams=rods.filter(q=>q.a[2]===q.z[2]&&q.a[2]>6.3&&Math.abs(q.z[1]-q.a[1])>gap)
    assert.equal(beams.length,1,name)
  }
})
