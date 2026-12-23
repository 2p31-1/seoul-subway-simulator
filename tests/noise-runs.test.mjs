import test from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {bareEdges,barriers,routeBarriers} from '../src/scene/verge.ts'
import {trackSection} from '../src/scene/way.ts'
import {sections,dangsan} from '../src/seoul/noise.ts'

function course(key,dir,station){
  const start=db[key].stops.findIndex(([,name])=>name===station)
  const {plan,tracks}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}

test('K2 rotation moves the cab marker, not the silver/teal changeover',()=>{
  for(const dir of [1,-1]){
    const pins=['시청','건대입구','구의'].map(station=>{
      const c=course('K2',dir,station)
      const run=routeBarriers(c).find(r=>r.style==='teal'&&r.side*dir*c.layoutSign(r.first)===-1)
      const d=dir>0?run.first:run.last
      const before=barriers(c,d-dir-.1,d-dir+.1)
      assert.ok(before.some(r=>r.side===run.side&&r.style==='silver'))
      return c.frame(d)
    })
    for(const p of pins)assert.ok(Math.hypot(p.x-pins[0].x,p.z-pins[0].z)<2)
  }
})

test('Sinnae walls follow shared Gyeongchun tracks, not the Gwangun feeder or tunnel',()=>{
  for(const key of ['Kf','KfG'])for(const dir of [1,-1]){
    const c=course(key,dir,'신내')
    const stop=c.stations.find(s=>s.stop.name==='신내')
    const at=m=>barriers(c,stop.d+dir*m-1,stop.d+dir*m+1)
    for(const [m,style] of [[195,'lowGlass'],[450,'clear'],[1500,'limeTall']]){
      const r=at(m).find(r=>r.style!=='pipeRail')
      assert.equal(r.style,style)
      assert.equal(r.side*c.layoutSign(r.first),dir)
    }
    assert.deepEqual(at(1050),[])
    if(key==='KfG')assert.ok(!routeBarriers(c).some(r=>r.style==='mosaic'))
  }
})

test('line 2 branch and bridge remain separate; section export is finite',()=>{
  for(const dir of [1,-1]){
    const c=course('K2S',dir,'용답')
    // Weeds climb to the street here, see sindap-bank.ts.
    assert.ok(!routeBarriers(c).some(r=>r.style==='greenMesh'))
    assert.ok(!routeBarriers(c).some(r=>r.style==='teal'))
  }
  // The depot lies on the left of trains running from Sindap to Yongdap.
  const c=course('K2S',-1,'신답'),from=c.stations.find(s=>s.stop.name==='신답')
  const to=c.stations.find(s=>s.stop.name==='용답')
  for(const [t,style] of [[.1,'masonry'],[.2,'greyTall'],[.5,'curb']]){
    const d=from.d+(to.d-from.d)*t
    assert.deepEqual(barriers(c,d-1,d+1).filter(r=>r.side*c.layoutSign(d)<0).map(r=>r.style),[style])
  }
  // Two kinds of wall meet here. No parapet is left standing beside them.
  const seam=from.d+(to.d-from.d)*.14,left=-c.layoutSign(seam)
  assert.deepEqual(bareEdges(c,seam-20,seam+20,left),[])
  const end=from.d+(to.d-from.d)*.93,[gap]=bareEdges(c,end-10,end+10,left)
  assert.ok(Math.abs(gap[0]-end)<1&&gap[1]===end+10)
  assert.equal(dangsan[120][0],0)
  assert.ok(dangsan[226][0]<dangsan[230][0]&&dangsan[230][1]===0&&dangsan[236][2]>8)
  assert.doesNotMatch(JSON.stringify(sections),/null/)
})

test('streamed Jungang decks retain both folded faces and the left Jungnang panels',()=>{
  for(const dir of [1,-1]){
    const c=course('Kf',dir,'회기')
    const at=name=>c.stations.find(p=>p.stop.name===name).d
    const materials=new Map()
    const kit={has:()=>true,ownSign(){},dropSign(){},material(name){
      if(!materials.has(name))materials.set(name,new MeshBasicMaterial({name}))
      return materials.get(name)
    }}
    for(const [from,to,t,expected,window] of [
      ['회기','중랑',.45,[-1,1],true],['회기','중랑',.71,[],false],
      ['회기','중랑',.84,[-1,1],false],['중랑','상봉',.22,[-1,1],false],
      ['중랑','상봉',.44,[-1,1],false],['중랑','상봉',.54,[-1,1],false]
    ]){
      const d=at(from)*(1-t)+at(to)*t,p=c.frame(d)
      const batch=trackSection(c,kit,d-6,d+6)
      // Inspect real buffered faces, not the interval lookup: dedicated
      // viaducts used to bypass verge() even when the survey matched.
      const sides=key=>{
        const found=new Set()
        for(const m of batch.group.children)if(m.material?.name===key){
          const pos=m.geometry.attributes.position
          for(let i=0;i<pos.count;i++){
            const x=(pos.getZ(i)-p.z)*p.dx-(pos.getX(i)-p.x)*p.dz
            found.add(Math.sign(x)*dir)
          }
        }
        return [...found].sort()
      }
      assert.deepEqual(sides('absorber'),expected,`${dir} ${from} ${t}`)
      assert.deepEqual(sides('acrylic'),window?expected:[])
      batch.dispose()
    }
    for(const m of materials.values())m.dispose()
  }
})

test('Hanyang has two folded panes opposite a low ribbed face; Jamsillaru is deeply folded metal',()=>{
  for(const dir of [1,-1]){
    const c=course('K2',dir,'시청')
    const pin=(from,to,t)=>{
      const at=name=>c.stations.find(p=>p.stop.name===name).d
      const d=at(from)*(1-t)+at(to)*t
      return barriers(c,d-1,d+1)
    }
    const leg=pin('한양대','뚝섬',.16)
    const face=side=>sections[leg.find(r=>r.side*c.layoutSign(r.first)*dir===side).style]
    assert.equal(face(-1).strips.filter(([key])=>key==='acrylic').length,2)
    assert.ok(face(-1).bend>0&&face(-1).foot>2)
    assert.ok(face(1).top<1.8&&face(1).ribs.length>0)
    const [wall]=pin('강변','잠실나루',.87)
    assert.equal(wall.side,0)
    const {top,strips}=sections[wall.style]
    assert.ok(top>=4&&!strips.some(([key])=>key==='acrylic'))
    const xs=strips[0][2].map(([x])=>x)
    assert.ok(xs.length>60&&Math.max(...xs)-Math.min(...xs)>.09)
  }
})

test('tall panes line both sides from Daerim to the Sindorim portal, open over the two bridges',()=>{
  for(const dir of [1,-1]){
    const c=course('K2',dir,dir>0?'대림':'신도림')
    const a=c.stations.find(s=>s.stop.name==='대림'),b=c.stations.find(s=>s.stop.name==='신도림'&&Math.abs(s.index-a.index)===1)
    const at=t=>barriers(c,a.d+(b.d-a.d)*t-1,a.d+(b.d-a.d)*t+1).filter(r=>r.style==='tallPane')
    for(const t of [.2,.45,.6]){
      const sides=at(t).flatMap(r=>r.side===0?[-1,1]:[r.side])
      assert.deepEqual(sides.sort((x,y)=>x-y),[-1,1],`${dir} ${t}`)
    }
    for(const t of [.37,.52])assert.deepEqual(at(t),[])
  }
})

test('the Gyeongui-Jungang line has the walls of the tracks it shares with Gyeongchun trains',()=>{
  for(const dir of [1,-1]){
    const kc=course('Kc',dir,dir>0?'왕십리':'양원'),kf=course('Kf',dir,dir>0?'청량리':'신내')
    const at=(c,name)=>c.stations.find(p=>p.stop.name===name).d
    // From 700 m past Cheongnyangni to 400 m past Jungnang.
    for(let u=700;u<3450;u+=50){
      const see=c=>{
        const d=at(c,'회기')+dir*(u-1326)
        return barriers(c,d-1,d+1).map(r=>r.side*c.layoutSign(d)*dir+r.style).sort()
      }
      assert.deepEqual(see(kc),see(kf),dir+' '+u)
    }
  }
})
