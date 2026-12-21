import assert from 'node:assert/strict'
import test from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {centre,dangsan,sections} from '../src/seoul/noise.ts'
import {rows} from '../src/seoul/noise-w4.ts'
import {barriers,routeBarriers,verge} from '../src/scene/verge.ts'
import {outerAxis} from '../src/scene/way.ts'

function route(key,dir,stop){
  const start=stop?db[key].stops.findIndex(s=>s[1]===stop):dir>0?0:db[key].stops.length-1
  const {plan,tracks}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}

// Capture the track-local coordinates of both sides without a renderer.
function profile(course,d){
  const sweeps=[],rods=[]
  const batch={course,kit:{has:()=>true},box(){},quad(){},
    coord:(d,x,y)=>[d,x,y],rod:(key,p,q)=>rods.push([p,q]),
    sweep(key,a,z,points,color,tile,step,shift,lum,banked,stretch,origin,height){
      sweeps.push({key,points:points.map(([x,y])=>[x+shift(d),height?height(d,x,y):y])})
    }}
  for(const side of [-1,1])verge(batch,d-4,d+4,side,t=>outerAxis(course,t,side),true)
  return {sweeps,rods}
}

test('Dangsan separates the low river wall, brown panels, glazing and rising cutting in either direction',()=>{
  assert.ok(dangsan[1][0]<2&&dangsan[100][0]===0&&dangsan[236][0]>5)
  for(const dir of [1,-1])for(const start of ['시청','당산']){
    const c=route('K2',dir,start)
    const station=c.stations.filter(p=>p.stop.code==='237').at(dir>0?-1:0)
    const at=m=>centre(c,station)-m*dir
    const styles=m=>barriers(c,at(m)-1,at(m)+1).map(r=>r.style)
    assert.deepEqual(styles(140),['bronze'])
    assert.deepEqual(styles(240),['bronze','bronzeGlass'])
    assert.deepEqual(styles(340),['bronzeGlass'])
    assert.deepEqual(styles(630),['cutting'])
    assert.deepEqual(styles(730),[])
    const d=at(630),{sweeps}=profile(c,d)
    const panes=sweeps.filter(s=>s.key==='acrylic')
    assert.equal(panes.length,4)
    assert.ok(panes.every(s=>s.points[0][1]>c.surfaceLevel(d)-c.frame(d).y))
    const median=sweeps.filter(s=>s.key==='cement'&&s.points.every(([x])=>Math.abs(x-1.93)<.08))
    assert.equal(median.length,1)
    assert.ok(median[0].points.every(([,y])=>y<1))
  }
})

test('surveyed faces are present in both directions and remain outside tunnels',()=>{
  for(const key of new Set(rows.map(r=>r[0])))for(const dir of [1,-1]){
    const c=route(key,dir),runs=routeBarriers(c)
    for(const [,from,to,lo,hi,side,style] of rows.filter(r=>r[0]===key)){
      const a=c.stations.find(p=>p.stop.name===from),b=c.stations.find(p=>p.stop.name===to)
      const d=a.d+(b.d-a.d)*(lo+hi)/2
      const dirSide=side*Math.sign(b.d-a.d)*c.layoutSign(d)
      const run=runs.find(r=>r.style===style&&r.side===dirSide&&r.first<=d&&r.last>d)
      assert.ok(run,`${key} ${dir} ${from} ${to} ${style}`)
      assert.ok(sections[style]&&!c.tunnel(run.first+1)&&!c.tunnel(run.last-1))
      if(style==='arch'){
        const {rods}=profile(c,d)
        const crowns=rods.filter(([,q])=>q[2]>10)
        assert.ok(crowns.length>=2&&crowns.every(([,q])=>Math.abs(q[1]-2.15)<.01))
      }
    }
  }
})
