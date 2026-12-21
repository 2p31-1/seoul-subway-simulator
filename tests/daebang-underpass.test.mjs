import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {daebangRail,underpassRoof} from '../src/scene/daebang.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
function road(key,type,dir){
  const run=runs.find(r=>r[2]===key&&r[1]===type&&r[3]===dir&&r[4].some(x=>x[0]===38))
  const {tracks,plan}=departure(db,key,run[4][0][0],dir,{run,at:0,runs:[],day:0})
  return new Course(plan.line,dir,tracks)
}
const stop=(c,name)=>c.stations.find(s=>s.stop.name===name)

for(const dir of [1,-1])test('the Gyeongbu main pair passes beneath all four Line 1 tracks at Daebang '+dir,()=>{
  const main=road('K1S','서울 급행',dir)
  for(const over of [road('K1','일반',1),road('K1','일반',-1),road('K1','급행',1),road('K1','급행',-1)]){
    let crossed=0,side
    const from=stop(over,'노량진').d,to=stop(over,'신길').d
    for(let d=Math.min(from,to);d<Math.max(from,to);d+=2){
      const p=over.frame(d)
      let q,best=Infinity
      for(let s=stop(main,'노량진').d;(stop(main,'신길').d-s)*dir>0;s+=dir*4){
        const r=main.frame(s),l=(r.x-p.x)**2+(r.z-p.z)**2
        if(l<best){best=l;q={...r,s}}
      }
      if(best<9){
        assert.ok(p.y-q.y>7&&p.y-q.y<8,'clearance '+(p.y-q.y))
        assert.ok(main.tunnel(q.s))
        assert.equal(underpassRoof(q.x,q.z),26.5)
      }
      const now=Math.sign((q.z-p.z)*p.dx-(q.x-p.x)*p.dz)
      if(side!==undefined&&now!==side)crossed++
      side=now
    }
    assert.equal(crossed,1)
  }
  // No platform on this pair, gentle ramps, level with Line 1 at Singil.
  assert.ok(stop(main,'대방').absent&&stop(main,'신길').absent&&!stop(main,'노량진').absent)
  assert.equal(main.frame(stop(main,'신길').d).y,Math.fround(22.3))
  for(let d=Math.min(stop(main,'노량진').d,stop(main,'영등포').d);d<Math.max(stop(main,'노량진').d,stop(main,'영등포').d);d+=5){
    assert.ok(Math.abs(main.grade(d))<.0145,'grade at '+d)
  }
})

test('mapped neighbours follow the level of their own pair',()=>{
  const local=road('K1','일반',1),main=road('K1S','서울 급행',1),express=road('K1','급행',1)
  for(const c of [main,local,express])for(let u=520;u<=1900;u+=20){
    const d=stop(c,'노량진').d+u,p=c.frame(d)
    // Tracks inside a tunnel are not in the yard map.
    if([-20,0,20].some(v=>c.tunnel(d+v)))continue
    assert.ok(Math.abs(daebangRail(local,p.x,p.z)-p.y)<(c===main?.25:.35),c.line.code+' '+u+' m')
  }
  assert.equal(daebangRail(road('K1S','서울 급행',1),-3000,5700),undefined)
})
