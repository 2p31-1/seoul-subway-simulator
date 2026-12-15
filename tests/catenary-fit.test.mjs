import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {hanLayout,hanPosition,hanSiding} from '../src/scene/han.ts'
import {hanSupport,overhead,support,supports} from '../src/scene/catenary.ts'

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
    supports(h.yongsan-520,h.yongsan+520,d=>{
      if(Math.abs(d-h.yongsan)<174)return
      const axes=[...hanLayout(c,d).positions,...hanSiding(c,d)]
      const b=fittings(c)
      support(b,d,axes,Math.min(...axes)-2.64,Math.max(...axes)+2.64)
      checkWires(b,d,axes)
      const feet=b.boxes.filter(q=>q.material==='cement')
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
}
