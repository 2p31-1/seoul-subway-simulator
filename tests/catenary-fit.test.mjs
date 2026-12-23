import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {hanLayout,hanPosition,hanSiding} from '../src/scene/han.ts'
import {guroLayout,guroStation} from '../src/scene/guro-yard.ts'
import {hanSupport,overhead,support,supports} from '../src/scene/catenary.ts'
import {gapAt} from '../src/scene/way.ts'
import {neighbourRoads} from '../src/scene/stations/neighbour.ts'

function fittings(course){
  const boxes=[]
  return {course,boxes,coord:(d,x,y)=>[d,x,y],rod(){},place(){},
    box:(material,d,x,y,w,h)=>boxes.push({material,d,x,y,w,h})}
}

function checkWires(b,d,axes){
  const held=(x,y)=>b.boxes.some(q=>q.d===d&&q.w<.15&&
    Math.abs(x-q.x)<=q.w/2&&Math.abs(y-q.y)<=q.h/2)
  for(const axis of axes){
    const p=overhead(b.course,d,axis)
    assert.ok(held(p.x,p.y+.013),'contact at '+d+' / '+axis)
    assert.ok(held(p.x,p.top),'messenger at '+d+' / '+axis)
    assert.ok(held(p.feed,p.height),'feeder at '+d+' / '+axis)
  }
}

for(const dir of [1,-1]){
  const {tracks,plan}=departure(db,'K1',38,dir)
  const c=new Course(plan.line,dir,tracks),h=c.track.han

  test('Yongsan turnout wires stay in their clips and mast bases reach the fill, direction '+dir,()=>{
    supports(h.yongsan-650,h.yongsan+650,d=>{
      if(Math.abs(d-h.yongsan)<174)return
      const axes=[...hanLayout(c,d).positions,...hanSiding(c,d)]
      const b=fittings(c)
      support(b,d,axes,Math.min(...axes)-2.64,Math.max(...axes)+2.64)
      const feet=b.boxes.filter(q=>q.material==='cement')
      const north=(h.yongsan-d)*dir
      if(north>=500&&north<=630){
        assert.equal(feet.length,0)
        if(north>=521&&north<=545||north>=551&&north<=572){
          checkWires(b,d,axes)
          assert.ok(b.boxes.some(q=>q.y+q.h/2+c.frame(d).y>=30.5))
        }else assert.equal(b.boxes.length,0)
        return
      }
      checkWires(b,d,axes)
      assert.ok(feet.length>=2&&feet.every(q=>q.y-q.h/2<=-.72))
    })
  })

  test('Han bridge shoes follow outer girders and all six suspensions fit their beams, direction '+dir,()=>{
    supports(Math.min(h.north,h.south),Math.max(h.north,h.south),d=>{
      const axes=hanLayout(c,d).positions,b=fittings(c)
      hanSupport(b,d,axes)
      checkWires(b,d,axes)
      if(hanPosition(h,d)<.45){
        // Upper faces of the outer steel girders in seoul-bridges.ts.
        const shoes=b.boxes.filter(q=>q.y-q.h/2<=.396&&q.y+q.h/2>=.396&&q.w>.5)
        for(const x of [axes[0]-dir*2.83,axes[1]+dir*2.83])
          assert.ok(shoes.some(q=>Math.abs(q.x-x)<1e-6))
      }else{
        const beams=b.boxes.filter(q=>q.y===6.37&&q.w>3)
        const plates=b.boxes.filter(q=>q.y===6.37&&q.w<.3)
        assert.equal(plates.length,18)
        for(const p of plates)assert.ok(beams.some(q=>Math.abs(q.x-p.x)+p.w/2<=q.w/2))
      }
    })
  })

  test('Gyeongwon single-line auxiliary wires straddle each pole, direction '+dir,()=>{
    for(const section of c.track.sections)if(section.single){
      supports(...section.single,d=>{
        const p=overhead(c,d,0)
        assert.ok(-dir*p.feed<2.41&&-dir*p.returnX>2.41)
      })
    }
  })

  test('Guro and Sindorim portals clear platforms, concourses and turnouts, direction '+dir,()=>{
    for(const service of ['K1','K1G']){
      const {plan,tracks}=departure(db,service,0,dir)
      const route=new Course(plan.line,dir,tracks)
      const guro=guroStation(route)
      const sindorim=route.stations.find(st=>st.stop.code==='140').d
      const yeongdeungpo=route.stations.find(st=>st.stop.code==='139').d
      for(const d of [guro,sindorim,yeongdeungpo+dir*440]){
        const b=fittings(route)
        support(b,d,[0,4],-2.7,6.7)
        assert.equal(b.boxes.length,0)
      }
      for(const [d,count] of [[guro-dir*21.6,8],[guro+dir*135,11],[sindorim,6]]){
        const axes=guroLayout(route,d).positions
        const b=fittings(route)
        support(b,d,axes,0,0)
        const held=[...new Set(axes)].slice(0,count)
        assert.equal(held.length,count)
        checkWires(b,d,held)
        assert.ok(b.boxes.every(p=>p.material!=='cement'))
      }
      supports(Math.min(sindorim,guro)-95,Math.max(sindorim,guro)+95,d=>{
        const axes=guroLayout(route,d).positions
        const b=fittings(route)
        support(b,d,axes,Math.min(...axes)-2.63,Math.max(...axes)+2.63)
        for(const {x} of b.boxes.filter(p=>p.material==='cement')){
          assert.ok(axes.every(q=>Math.abs(q-x)>2.6))
          const outer=(x-axes[0])*dir
          if(Math.abs(d-sindorim)<=105)assert.ok(outer<0||outer>14)
          if(Math.abs(d-guro)<=105)assert.ok(outer<0||outer>9.16)
        }
      })
    }
  })
}

test('Sangbong masts stand clear of the refuge track beside the platform',()=>{
  for(const dir of [1,-1]){
    const {tracks,plan}=departure(db,'Kc',dir>0?0:-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='K120')
    let moved=0
    supports(st.d-90,st.d+90,d=>{
      const b=fittings(c),gap=gapAt(c,d),[left,right]=dir>0?[-10.55,gap+2.61]:[-2.61,gap+10.55]
      support(b,d,[0,gap],left,right)
      const feet=b.boxes.filter(q=>q.material==='cement').map(q=>q.x)
      assert.equal(feet.length,2)
      const [{axis}]=neighbourRoads(c,d-1,d+1)
      for(const x of feet)assert.ok(Math.abs(x-axis(d))>1.98,d+' '+x)
      if(!feet.includes(left)||!feet.includes(right))moved++
    })
    assert.ok(moved>3)
  }
})
