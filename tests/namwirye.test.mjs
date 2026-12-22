import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {namwiryeApproach} from '../src/scene/namwirye.ts'
import {gapAt} from '../src/scene/way.ts'
import {supports} from '../src/scene/catenary.ts'

function section(dir){
  const {plan,tracks}=departure(db,'K8',dir===1?0:db.K8.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='821')
  const gap=gapAt(c,st.d),e=st.edge
  const aprons=[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}})
  const boxes=[],faces=[],sweeps=[],quads=[]
  b.box=(...args)=>boxes.push(args)
  b.face=(...args)=>faces.push(args)
  b.sweep=(...args)=>sweeps.push(args)
  b.quad=(...args)=>quads.push(args)
  return {b,c,st,gap,aprons,boxes,faces,sweeps,quads}
}

test('Namwirye has separate entrances, a covered crossing and window signs in both directions',()=>{
  const labels={exit:'exit',led:'led',platform:'platform',nameFor:far=>far?'other':'here'}
  for(const dir of [1,-1]){
    const {b,c,st,gap,aprons,boxes,faces,quads}=section(dir)
    const f=c.line.train.floor-.026
    assert.ok(st.outside)
    openStation(b,st,aprons,labels,f,gap,()=>{})
    const exits=faces.filter(([key])=>key==='exit')
    assert.equal(exits.length,2)
    const side=x=>Math.sign(x-gap/2)*dir
    const steps=boxes.filter(([key])=>key==='granite')
    assert.equal(steps.length,40)
    assert.ok(steps.every(([,,x])=>side(x)===-1))
    assert.ok(exits.some(([,,x,,,,yaw])=>side(x)===1&&yaw===-dir*Math.PI/2))
    assert.ok(exits.some(([,,x,,,,yaw])=>side(x)===-1&&yaw===(dir===1?0:Math.PI)))
    // The station building fills the road side, clear of the platform roof.
    const origin=b.coord(st.d,gap/2,0),out=b.coord(st.d,gap/2+dir,0).sub(origin)
    const reach=quads.flatMap(([,...q])=>q.slice(0,4)).map(v=>v.clone().sub(origin).dot(out))
    assert.ok(Math.min(...reach)>11&&Math.max(...reach)>44&&Math.max(...reach)<52,Math.min(...reach)+' '+Math.max(...reach))
    for(const key of ['here','other']){
      const boards=faces.filter(([name])=>name===key)
      assert.ok(boards.length>=2)
      for(const [,,x,,width,height,yaw] of boards){
        assert.equal(Math.sign(x-gap/2),key==='here'?st.side:-st.side)
        assert.ok(yaw*(x-gap/2)<0)
        assert.ok(Math.abs(width/height-960/512)<.01)
      }
    }
    for(const [key,d,x,y,w,h] of boxes){
      if(y-h/2>c.line.train.height+.16||y+h/2<0)continue
      for(const axis of [0,gap])assert.ok(Math.abs(x-axis)-w/2>=1.52,key+' at '+(d-st.d))
    }
  }
})

test('Namwirye approach walls and masts are continuous over streamed sections, facing the same neighbourhood both ways',()=>{
  const reference=[]
  for(const dir of [1,-1]){
    const {b,c,st,boxes,sweeps}=section(dir)
    const limits=c.track.zones.map(z=>z[0]).filter(d=>Math.abs(d-st.d)<575)
    assert.equal(limits.length,2)
    const expected=[]
    for(const [a,z] of [[limits[0],st.d-st.half],[st.d+st.half,limits[1]]]){
      supports(a,z,d=>expected.push(d))
      for(let d=a;d<z;d+=59.93){
        const end=Math.min(z,d+59.93)
        assert.equal(c.nearest((d+end)/2).stop.code,'821')
        assert.equal(!!c.tunnel((d+end)/2),false)
        namwiryeApproach(b,d,end,st)
      }
    }
    const feet=boxes.filter(([key,,, ,w,,l])=>key==='cement'&&w===.72&&l===.8)
    assert.deepEqual(feet.map(([,d])=>d),expected.flatMap(d=>[d,d]))
    const panels=sweeps.filter(([key])=>key==='glass')
    for(const side of [-1,1]){
      const runs=panels.filter(([,a,,profile])=>Math.sign(profile[0][0]-gapAt(c,a)/2)*dir===side)
      const length=runs.reduce((total,[,a,z])=>total+z-a,0)
      assert.ok(Math.abs(length-(side<0?207:303))<.001)
    }
    const posts=boxes.filter(([key,,,,w,h])=>key==='base'&&w===.15&&h===3.02)
      .map(([,d,x])=>[Math.sign(x-gapAt(c,d)/2)*dir,Math.round((d-st.d)*dir)]).sort()
    assert.ok(posts.length>150)
    if(dir===1)reference.push(...posts)
    else assert.deepEqual(posts,reference)
    assert.ok(boxes.every(([key,,,,,height])=>key!=='cement'||height<7))
  }
})
