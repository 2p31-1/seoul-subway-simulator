import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {gapAt,isTube,proportions} from '../src/scene/way.ts'
import {uiMouths,uiReach,uiTunnel} from '../src/scene/stations/ui-tunnel.ts'

for(const dir of [1,-1]){
  const {plan,tracks}=departure(db,'Kl',0,dir),c=new Course(plan.line,dir,tracks)
  const at=code=>c.stations.find(s=>s.stop.code===code)
  test('Ui-Sinseol runs in a box north of Hwagye and in bores to the south '+dir,()=>{
    for(const [a,b] of [['S110','S111'],['S112','S113'],['S113','S114']])
      assert.equal(isTube(c,(at(a).d+at(b).d)/2),false,a)
    for(const [a,b] of [['S117','S118'],['S119','S120'],['S121','S122']]){
      const d=(at(a).d+at(b).d)/2
      assert.equal(isTube(c,d),true,a)
      assert.ok(Math.abs(gapAt(c,d)-7.2)<.01)
    }
    // Samyang end only.
    const u=at('S114').d,v=at('S115').d
    assert.equal(isTube(c,u+(v-u)*.25),false)
    assert.equal(isTube(c,u+(v-u)*.75),true)
    for(const s of c.stations)assert.equal(isTube(c,s.d),false)
  })
  test('Ui-Sinseol bores clear the train at every mouth '+dir,()=>{
    const {tubeR,cy}=proportions(c),{width,height,length}=c.line.train
    assert.equal(uiMouths(c).length%2,0)
    for(const {d} of uiMouths(c)){
      const lean=height*Math.abs(Math.sin(c.frame(d).roll)),swing=Math.abs(c.curvature(d))*length**2*.066
      const need=y=>width/2+lean*y/height+swing+.05
      for(const y of [.3,2,height+.1])assert.ok(uiReach(y,tubeR,cy)>need(y),d+' '+y)
      // The walkway railing starts 1.76 m out and is 1.86 m high.
      assert.ok(1.76>need(1.86),'railing '+d)
    }
  })
  test('Ui-Sinseol opens into halls at its crossovers '+dir,()=>{
    // One vault over both roads runs 90 m out of Sinseol-dong.
    const end=at('S122'),far=Math.min(...uiMouths(c).map(({d})=>Math.abs(d-end.d)))
    assert.ok(Math.abs(far-end.half-90)<.01,String(far-end.half))
    const boxes=[],batch={course:c,kit:{has:()=>true,material:()=>({})},sweep(){},place(){},frame:d=>c.frame(d),
      box:(key,d,x)=>{if(key==='column')boxes.push(d)}}
    const south=Math.sign(end.d-at('S110').d)
    const piers=(code,way,a,z)=>{
      const s=at(code),p=s.d+way*(s.half+a),q=s.d+way*(s.half+z)
      boxes.length=0
      uiTunnel(batch,Math.min(p,q),Math.max(p,q),false)
      return boxes.length
    }
    for(const [code,way,z] of [['S122',-south,60],['S111',south,150],['S111',-south,20],['S110',south,40]])assert.equal(piers(code,way,1,z),0,code)
    assert.ok(piers('S111',south,160,220)>10)
    assert.ok(piers('S113',south,10,100)>10)
  })
}
