import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {belowConcourse} from '../src/scene/openStation.ts'
import {platformExits} from '../src/scene/platform-access.ts'
import {railViaduct} from '../src/scene/rail-ground.ts'

function konkuk(route,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(p=>p.stop.name==='건대입구')
  const model=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  const {batch,gap,aprons,floor}=model,boxes=[],sweeps=[]
  for(const b of [batch,model.slideA,model.slideB,model.steps]){
    b.add=b.sweep=b.rod=b.quad=()=>{}
  }
  // Keep PlatformBatch's tread capture so exits come from the actual stairs.
  const box=batch.box.bind(batch)
  batch.box=(...args)=>{
    const [key,d,x,y,w,h,l]=args
    boxes.push({key,d,x,y,w,h,l})
    box(...args)
  }
  batch.sweep=(key,a,z,points,color,tile,step,shift,lum,banked,stretch)=>{
    const xs=points.map(p=>p[0]*(stretch?.(a)??1)+(shift?.(a)??0)),ys=points.map(p=>p[1])
    sweeps.push({key,a,z,xs,ys,left:Math.min(...xs),right:Math.max(...xs),low:Math.min(...ys),high:Math.max(...ys)})
  }
  model.platform()
  model.furniture()
  model.canopy()
  batch.registerExits(st,gap,aprons)
  if(route==='K2')railViaduct(batch,st.d-st.half,st.d+st.half,()=>0,()=>gap,false,st)
  return {c,st,gap,aprons,floor,boxes,sweeps,outdoor:model.outdoor,exits:platformExits(c,st)}
}

for(const dir of [-1,1]){
  test('K2 212 keeps both side canopies without an overhead concourse, direction '+dir,()=>{
    const {st,gap,aprons,boxes,sweeps}=konkuk('K2',dir)
    assert.equal(st.stop.code,'212')
    assert.ok(!boxes.some(b=>b.y>6&&b.l>5&&b.x-b.w/2<0&&b.x+b.w/2>gap),'no overpass spanning both tracks')
    assert.equal(aprons.length,2)
    for(const {left,right} of aprons){
      assert.ok(sweeps.some(s=>s.key==='base'&&s.low>4&&s.left<=left&&s.right>=right&&
        s.a<=st.d-st.half&&s.z>=st.d+st.half),'continuous platform canopy')
    }
  })

  test('K2 212 stairs at both ends descend to the second floor, direction '+dir,()=>{
    const {c,st,aprons,floor,sweeps,exits,boxes}=konkuk('K2',dir)
    const heads=boxes.filter(b=>b.key==='cement'&&b.w>10&&b.h>.8&&Math.abs(b.d-st.d)<74)
    assert.ok(heads.length>0)
    for(const b of heads){
      assert.ok(Math.abs(b.y+b.h/2+5.12)<.01,'crosshead meets the underside of 2F')
      assert.ok(c.frame(b.d).y+b.y-b.h/2-c.surfaceLevel(b.d)>6,'street remains clear')
    }
    assert.equal(exits.length,2)
    for(const offset of [-40,40]){
      const d=st.d+offset
      const exit=exits.find(e=>Math.abs((e.d+e.endD)/2-d)<1)
      assert.ok(exit)
      assert.equal(exit.steps,38)
      assert.ok(Math.abs(exit.endY-(floor-5.928))<.01)
      for(const {left,right} of aprons){
        const x=(left+right)/2
        assert.ok(sweeps.some(s=>s.key==='granite'&&s.a<exit.endD&&s.z>exit.endD&&
          s.left<x&&s.right>x&&Math.abs(s.high-exit.endY)<.01&&s.low>=-5.13),
          '2F floor meets the stair landing and preserves clearance below')
        // Check individual faces: the U-shaped hall shell encloses empty air.
        assert.ok(!sweeps.some(s=>s.a<d&&s.z>d&&s.xs.some((u,i)=>{
          if(!i||(u<x)===(s.xs[i-1]<x))return false
          const y=s.ys[i]+(x-u)*(s.ys[i-1]-s.ys[i])/(s.xs[i-1]-u)
          return y<=floor&&y>exit.endY+.01
        })),
          'platform and supporting deck leave the stairwell open')
      }
    }
  })

  test('K7 727 retains its underground platform and upward stairs, direction '+dir,()=>{
    const {st,outdoor,exits}=konkuk('K7',dir)
    assert.equal(st.stop.code,'727')
    assert.equal(outdoor,false)
    assert.equal(belowConcourse(st),false)
    const up=exits.filter(e=>e.endY>e.y),down=exits.filter(e=>e.endY<e.y)
    assert.equal(up.length,1)
    // Open stairs of line 7 end at the ceiling, without a ticket hall.
    assert.equal(up[0].steps,32)
    // One platform also has stairs that lead down beside its wall.
    assert.equal(down.length,dir>0?1:0)
  })
}
