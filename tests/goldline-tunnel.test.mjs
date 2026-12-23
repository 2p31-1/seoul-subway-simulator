import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt} from '../src/scene/way.ts'
import {goldlineCuts,goldlineLink,goldlinePower,goldlineShape,goldlineSplits,goldlineTunnel,goldlineWalk} from '../src/scene/goldline-tunnel.ts'

const course=(key,dir)=>{
  const {plan,tracks}=departure(db,key,dir>0?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const stop=(c,code)=>c.stations.find(s=>s.stop.code===code).d
const between=(c,a,b)=>(stop(c,a)+stop(c,b))/2

test('The Goldline is a box to Gurae, then a vault that opens into piers at every station',()=>{
  for(const dir of [1,-1]){
    const c=course('Km',dir)
    assert.equal(goldlineShape(c,between(c,'G100','G101')),'box')
    assert.equal(goldlineShape(c,stop(c,'G101')-dir*200),'piers')
    assert.equal(goldlineShape(c,stop(c,'G101')+dir*200),'vault')
    for(let i=101;i<109;i++)assert.equal(goldlineShape(c,between(c,'G'+i,'G'+(i+1))),'vault')
    for(let i=101;i<110;i++)assert.equal(goldlineShape(c,stop(c,'G'+i)),'piers')
    for(const d of goldlineCuts(c))assert.notEqual(goldlineShape(c,d-.5),goldlineShape(c,d+.5))
  }
  assert.equal(goldlineCuts(course('Ke',1)).length,0)
})

test('Nothing in the Goldline bores reaches the path of a train on either road',()=>{
  for(const dir of [1,-1]){
    const c=course('Km',dir)
    for(const d of [between(c,'G100','G101'),between(c,'G103','G104'),stop(c,'G101')+dir*200]){
      const b=new Batch(c,{has:()=>true}),points=[]
      b.rod=()=>{}
      b.box=(key,at,x,y,w,h)=>{for(const u of [-1,1])for(const v of [-1,0,1])points.push([at,x+u*w/2,y+v*h/2])}
      b.pole=(key,at,x,y,r,h)=>{for(const u of [-1,1])for(const v of [-1,1])points.push([at,x+u*r,y+v*h/2])}
      b.sweep=(key,a,z,line,color,tile,step,shift,lum,banked,stretch)=>{
        for(const at of [a,d,z])for(let i=1;i<line.length;i++)for(let k=0;k<=8;k++){
          const [x,y]=[0,1].map(j=>line[i-1][j]+(line[i][j]-line[i-1][j])*k/8)
          points.push([at,shift(at)+x*(stretch?.(at)??1),y])
        }
      }
      goldlineTunnel(b,d-28,d+28)
      assert.ok(points.length>200)
      const {width,height}=c.line.train
      for(const [at,x,y] of points)for(const road of [0,gapAt(c,at)])
        assert.ok(y<-.1||y>height+.25||Math.abs(x-road)>width/2+.24,[dir,d,at,x,y].join())
    }
  }
})

test('The walkway stops at the two crossovers whichever way the train runs',()=>{
  for(const dir of [1,-1]){
    const c=course('Km',dir),at=(a,b,u)=>stop(c,a)+(stop(c,b)-stop(c,a))*u
    assert.ok(!goldlineWalk(c,at('G106','G107',.785)))
    assert.ok(!goldlineWalk(c,at('G108','G109',.965)))
    assert.ok(goldlineWalk(c,at('G106','G107',.7)))
    // The same rails whichever road the player is on.
    const p=at('G108','G109',.945),q=at('G108','G109',.985),l=goldlineLink(c,p,q),gap=gapAt(c,l.start)
    assert.ok(Math.abs(l.axis(l.start)-(dir>0?0:gap))<1e-6&&Math.abs(l.axis(l.end)-(dir>0?gap:0))<1e-6)
    assert.ok(l.low>Math.min(p,q)&&l.high<Math.max(p,q))
    assert.equal(goldlineSplits(c).length,goldlineCuts(c).length+4)
  }
})

test('The power rail keeps to the wall and never lies along a platform',()=>{
  for(const dir of [1,-1]){
    const c=course('Km',dir),bore=between(c,'G103','G104')
    assert.deepEqual([goldlinePower(c,bore,false),goldlinePower(c,bore,true)],[-1,1])
    for(const s of c.stations){
      const island=s.layout==='island'
      assert.deepEqual([goldlinePower(c,s.d,false),goldlinePower(c,s.d,true)],island?[-1,1]:[1,-1],s.stop.code)
      // The own platform lies between the roads only at an island.
      assert.equal(s.side>0,island,s.stop.code)
    }
  }
})
