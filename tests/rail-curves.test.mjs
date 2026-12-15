import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt} from '../src/scene/way.ts'
import {joinExpressLeg,smoothRailCurves} from '../src/seoul/rail-curves.ts'

function compare(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return [false,true].map(smoothCurves=>new Course(plan.line,dir,tracks,{smoothCurves}))
}
function peaks(c,name){
  const d=c.stations.find(s=>s.stop.name===name).d
  let angle=0,slope=0
  for(let i=Math.ceil((d-400)/2)*2;i<d+400;i+=2){
    angle=Math.max(angle,Math.abs(c.frame(i+2).yaw-c.frame(i-2).yaw))
    slope=Math.max(slope,Math.abs(c.curvature(i+2)-c.curvature(i-2))/4)
  }
  return {angle,slope}
}

for(const dir of [1,-1]){
  test('short changes of heading ease off on both metro and light rail '+dir,()=>{
    for(const [key,name] of [['K7','신풍'],['K6','안암'],['Kl','삼양사거리']]){
      const [before,after]=compare(key,dir)
      const a=peaks(before,name),b=peaks(after,name)
      assert.ok(b.angle<a.angle*.96,key)
      assert.ok(b.slope<a.slope*.9,key)
      assert.equal(before.length,after.length)
      for(let d=0;d<before.length;d+=2){
        const p=before.frame(d),q=after.frame(d)
        assert.ok(Math.hypot(p.x-q.x,p.z-q.z)<(before.tunnel(d)?2:.6))
        assert.equal(p.y,q.y)
        assert.equal(p.pitch,q.pitch)
        assert.equal(gapAt(before,d),gapAt(after,d))
      }
    }
  })
  test('station faces, sidings, surveyed structures and bridge alignments stay fixed '+dir,()=>{
    for(const key of ['K1','Kc','K9']){
      const [before,after]=compare(key,dir)
      function fixed(d){
        const p=before.frame(d),q=after.frame(d)
        assert.equal(p.x,q.x,key+' '+d)
        assert.equal(p.z,q.z,key+' '+d)
        assert.ok(Math.abs(p.yaw-q.yaw)<1e-9)
      }
      for(const [i,s] of before.stations.entries()){
        assert.equal(s.d,after.stations[i].d)
        assert.ok(Math.abs(s.edge-after.stations[i].edge)<1e-9)
        const bound=s.half+(s.siding?140:18)
        for(let d=s.d-bound;d<=s.d+bound;d+=6)fixed(d)
      }
      for(const [a,b] of before.track.water)for(let d=a;d<=b;d+=2)fixed(d)
    }
  })
}

test('constant-radius control polygons and straight tangents remain unchanged',()=>{
  const n=801
  for(const radius of [60,160,Infinity]){
    const x=new Float64Array(n),z=new Float64Array(n)
    for(let i=0;i<n;i++){
      x[i]=Number.isFinite(radius)?radius*Math.cos(i*2/radius):i*2
      z[i]=Number.isFinite(radius)?radius*Math.sin(i*2/radius):0
    }
    const a=x.slice(),b=z.slice()
    smoothRailCurves(x,z,new Uint8Array(n).fill(1),{code:'Kl'}, {stops:[]},()=>0,2,500)
    assert.deepEqual(x,a)
    assert.deepEqual(z,b)
  }
})

test('a local stop pin cannot send an express backwards or sideways at departure',()=>{
  for(const [key,field,dir,station] of [
    ['K1','north',1,'동두천'],['K1','north',-1,'광운대'],
    ['Kd','fast',-1,'고색'],['K1','fast',1,'용산'],['K1','fast',-1,'동인천']
  ]){
    const route=db[key],base=dir===1?route.forward:route.back
    const [first,express]=route[field][dir===1?0:1]
    const src=[...base.slice(0,first),...express,...base.slice(first+express.length)]
    const original=structuredClone(src[first])
    const fitted=joinExpressLeg(src,first)
    assert.deepEqual(src[first],original)
    assert.notEqual(fitted[first],src[first])
    assert.equal(fitted[first][0],src[first][0])
    assert.equal(fitted[first].at(-1),src[first].at(-1))
    const [x,z]=src[first][0],[a,b]=src[first-1].at(-2)
    const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/'+key+'-0.bin',import.meta.url))))
    const run=runs.find(r=>r[2]===key&&r[3]===dir&&r[1]===(field==='north'?'경원 급행':'급행')&&
      r[4].some(([i])=>route.stops[i][1]===station))
    const {plan,tracks}=departure(db,key,run[4][0][0],dir,{run,at:0,day:0,runs:[]})
    const c=new Course(plan.line,dir,tracks)
    const at=c.track.path.find(p=>p[0]===x&&p[1]===z)[2]
    for(let d=at-10;d<=at+110;d+=2){
      const p=c.frame(d)
      assert.ok(p.dx*(x-a)+p.dz*(z-b)>.9*Math.hypot(x-a,z-b),station)
      assert.ok(Math.abs(c.frame(d+2).yaw-c.frame(d-2).yaw)<Math.PI/120,station)
    }
  }
})
