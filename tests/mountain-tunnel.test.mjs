import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {mountainSection,mountainLining,vaultPoint} from '../src/scene/mountain-tunnel.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,isTube} from '../src/scene/way.ts'
import db from '../public/data/seoul.json' with {type:'json'}

test('Rural double track has a continuous arch with both roads clear of columns',()=>{
  for(const key of ['Kf','KfG','Kh','Kc','K4'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks)
    const portals=c.track.zones.filter(([d,inside])=>inside&&d>0&&mountainSection(c,d))
    assert.ok(portals.length,key+' '+dir)
    for(const [d] of portals){
      const w=gapAt(c,d)
      if(isTube(c,d))continue
      assert.ok(w>3.3&&Number.isFinite(w))
      const b=new Batch(c,{})
      b.add=()=>{}
      b.box=(_,at,x,y,width)=>{
        const gap=gapAt(c,at)
        assert.ok(x+width/2 < -2 || x-width/2 > gap+2)
      }
      mountainLining(b,d,d+20,p=>gapAt(c,p))
      for(let i=0;i<=28;i++){
        const {x,y}=vaultPoint(w,i)
        const road=Math.min(Math.abs(x),Math.abs(x-w))
        if(road<1.83)assert.ok(y>4.5)
        if(road<.5)assert.ok(y>c.line.train.wire+.18)
      }
    }
  }
})
test('Metro tunnel in the centre of Seoul keeps its own structure',()=>{
  const {plan,tracks}=departure(db,'K1',0,1)
  const c=new Course(plan.line,1,tracks)
  for(const name of ['시청','종각','청량리']){
    const s=c.stations.find(p=>p.stop.name===name)
    assert.equal(mountainSection(c,s.d),false)
  }
})
