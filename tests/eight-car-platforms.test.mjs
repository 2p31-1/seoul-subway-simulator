import {test} from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt} from '../src/scene/way.ts'
import {scissorsAxes} from '../src/scene/gaehwa.ts'
import {platformEnd} from '../src/scene/turnout.ts'
import {spareCars} from '../src/scene/spare-cars.ts'
import {stopGuidePosition} from '../src/scene/stop-guide.ts'

const near=(a,b,tolerance=.001)=>assert.ok(Math.abs(a-b)<tolerance,`${a} vs ${b}`)
const material=new MeshBasicMaterial()
const load=(key,dir)=>{
  const {plan,tracks}=departure(db,key,dir===1?0:key==='K9'?37:36,dir)
  return new Course(plan.line,dir,tracks)
}
for(const key of ['K9','K9X'])for(const dir of [1,-1]){
  const c=load(key,dir)
  test(`${key} ${dir} – platforms fit eight cars up to Sports Complex and six beyond`,()=>{
    for(const st of c.stations){
      const code=+st.stop.code,ends=[-1,1].map(s=>s*(platformEnd(c,st,s)-st.d))
      if(code===901){
        near(ends[dir>0?1:0],107.6)
        near(ends[dir>0?0:1],65)
      }else for(const end of ends)near(end,code<=930?82.5:65)
      // The platform is level, and the train stands wholly beside it.
      if(code>902&&code<=930)for(let d=-82;d<=82;d+=4)near(c.frame(st.d+d).y,c.frame(st.d).y,.02)
      const spare=spareCars(c,st)
      assert.equal(spare.length,code===902||code>930?0:2,st.stop.name)
      for(const d of spare){
        assert.ok(Math.abs(d-st.d)>=c.halfTrain+c.lengthOfCar/2)
        assert.ok(d-10>=platformEnd(c,st,-1)&&d+10<=platformEnd(c,st,1),st.stop.name)
      }
    }
  })
  test(`${key} ${dir} – gates beside the missing cars stay shut behind the chains`,()=>{
    for(const code of ['901','903','905','915','925','929','933']){
      const st=c.stations.find(s=>s.stop.code===code)
      if(!st)continue
      const station=new Station(c,{material:()=>material,has:()=>true,remove(){},ownSign(){},tile:{}},st,{},null,{})
      const moving=[],fixed=[],posts=[]
      for(const [b,list] of [[station.batch,fixed],[station.slideA,moving],[station.slideB,moving]]){
        b.add=()=>{}
        b.box=(mat,d,x,y,w,h,l)=>{if(mat==='glass'&&Math.abs(h-2.04)<.001)list.push(d)}
      }
      station.batch.pole=(mat,d,x,y,r,h)=>{if(mat==='steel'&&Math.abs(h-.93)<.001)posts.push({d,x})}
      station.batch.rod=()=>{}
      station.platform()
      station.platformDoors()
      station.batch.sweep=()=>{}
      const {aprons,wall}=station
      if(code==='901')continue
      const spare=spareCars(c,st),bypass=st.siding==='bypass'
      assert.equal(moving.length,bypass?0:48,code)
      for(const d of moving)assert.ok(Math.abs(d-st.d)<c.halfTrain,code)
      const beyond=fixed.filter(d=>Math.abs(d-st.d)>c.halfTrain)
      // Sinnonhyeon has a third face behind the Gaehwa-bound platform.
      const faces=st.siding&&!bypass&&st.siding!=='through'?4:code==='925'?3:2
      assert.equal(beyond.length,spare.length*8*faces,code)
      assert.equal(posts.length>0,spare.length>0,code)
      for(const {d,x} of posts){
        near(Math.abs(d-st.d),c.halfTrain+1.3)
        assert.ok(aprons.some(p=>x>p.left&&x<p.right),code+' '+x+' '+wall)
      }
    }
  })
}
test('The stop display is on the pane between the first two spare gates',()=>{
  for(const [dir,code,offset] of [[1,'917',5.72],[-1,'917',5.72],[1,'901',5.72],[-1,'901',3.46],[1,'933',3.46]]){
    const c=load('K9',dir),st=c.stations.find(s=>s.stop.code===code)
    near(stopGuidePosition(c,st).d-st.d-c.halfTrain,offset)
  }
})
test('The longer platform at Gaehwa ends before its two roads close up to the scissors',()=>{
  for(const dir of [1,-1]){
    const c=load('K9',dir),st=c.stations.find(s=>s.stop.code==='901'),at=t=>st.d+dir*t
    for(const t of [-60,0,65,107])near(gapAt(c,at(t)),gapAt(c,st.d),.05)
    const [a,b]=scissorsAxes(c,at(215))
    near(a+b,gapAt(c,at(215)))
    for(const t of [175,195,215,235,255])near(gapAt(c,at(t)),gapAt(c,at(215)),.45)
  }
})
for(const dir of [1,-1])test(`Kg ${dir} – platforms from Gangnam to Pangyo reach a car beyond each end of the train`,()=>{
  const n=db.Kg.stops.length-1,{plan,tracks}=departure(db,'Kg',dir===1?0:n,dir),c=new Course(plan.line,dir,tracks)
  for(const st of c.stations){
    const long=['D07','D08','D09','D11'].includes(st.stop.code)
    if(long)near(st.half,82.5)
    else assert.ok(st.half<=c.halfTrain+16,st.stop.name)
    for(let d=-st.half;d<=st.half;d+=4)near(c.frame(st.d+d).y,c.frame(st.d).y,.02)
  }
})
