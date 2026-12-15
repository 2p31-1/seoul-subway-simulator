import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gwangmyeongLayout} from '../src/scene/gwangmyeong.ts'
import {openStation} from '../src/scene/openStation.ts'
import {gapAt} from '../src/scene/way.ts'
import {waysidePlan} from '../src/scene/waysidePlan.ts'

function shuttle(dir){
  const {plan,tracks}=departure(db,'K1G',dir===1?0:db.K1G.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.code==='P144-1')
  return {c,st,...gwangmyeongLayout(st.d,dir)}
}

test('Gwangmyeong platform tracks keep the same east–west order for both shuttle stop positions',()=>{
  const arrival=shuttle(1),departure=shuttle(-1)
  assert.equal(arrival.st.platform,'5')
  assert.equal(departure.st.platform,'6')
  assert.equal(arrival.tracks[0],0)
  assert.equal(departure.tracks[7],0)
  for(let i=0;i<8;i++)assert.ok(Math.abs(arrival.tracks[i]+departure.tracks[i]-61.7)<1e-6)
  for(const {c,st,start,end,center} of [arrival,departure]){
    assert.equal(st.side,-1)
    assert.ok(c.tunnel(st.d))
    assert.equal(end-start,445)
    assert.ok(start<st.d-c.halfTrain&&end>st.d+c.halfTrain)
    for(const d of [start,center,st.d,end])assert.ok(Math.abs(gapAt(c,d)-61.7)<.01)
    assert.ok(waysidePlan(c).every(site=>site.d<start||site.d>end))
  }
  // The two platforms use different OSM nodes. Their midpoints and the
  // centre pair of KTX bypass tracks should line up in world coordinates.
  for(let i=0;i<8;i++){
    const p=arrival.c.place(arrival.center,arrival.tracks[i],0)
    const q=departure.c.place(departure.center,departure.tracks[i],0)
    assert.ok(Math.hypot(p.x-q.x,p.z-q.z)<1.5)
  }
})

test('Gwangmyeong hall has four unobstructed platforms, six bridges and overhead wire on all eight tracks',()=>{
  for(const dir of [1,-1]){
    const {c,st,start,end,tracks}=shuttle(dir)
    const b=new Batch(c,{}),platforms=[],wires=[],bridges=[],heads=[],numbers=new Set()
    const labels={nameFor:()=>'',map:'map',ads:['a','b','c','d'],exit:'exit'}
    b.add=()=>{}
    b.sweep=(key,a,z,points,_color,_tile,_step,axis,_lum,banked)=>{
      assert.ok(a>=start&&z<=end&&a<z)
      if(key==='granite')platforms.push(points)
      if(key==='steel'&&axis&&points[1][1]>=4.6&&points[1][1]<=5.08){
        const x=axis(st.d),shuttle=x===tracks[0]||x===tracks[7]
        assert.equal(points[1][1],shuttle?c.line.train.wire:5.08)
        assert.equal(banked,shuttle)
        wires.push(x)
      }
      if(key==='chrome')heads.push(points[0][0])
    }
    b.box=(key,d,x,y,w,h)=>{
      if(key==='cement'&&w===90&&h===.88)bridges.push(d)
      if(y+h/2<.2||y-h/2>4.56||d<start||d>end)return
      for(const axis of tracks){
        assert.ok(Math.abs(axis-x)-w/2>=1.61,`${dir} ${key} at ${d} fouls track ${axis}`)
      }
    }
    b.pole=(key,d,x,y,r,h)=>b.box(key,d,x,y,r*2,h)
    b.face=key=>{if(key.startsWith('gwangmyeong-platform-'))numbers.add(key)}
    openStation(b,st,[],labels,c.line.train.floor-.026,61.7,()=>{})
    assert.equal(platforms.length,4)
    assert.equal(bridges.length,6)
    assert.equal(numbers.size,6)
    assert.equal(heads.length,12)
    assert.deepEqual(wires,tracks)
    for(const axis of tracks)for(const points of platforms){
      assert.ok(points[0][0]-axis>=1.61||axis-points.at(-1)[0]>=1.61)
    }
  }
})
