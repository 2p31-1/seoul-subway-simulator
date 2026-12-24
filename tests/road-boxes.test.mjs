import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {railDecks} from '../src/scene/rail-ground.ts'
import {roadBox,roadBoxes} from '../src/scene/stations/road-boxes.ts'

for(const dir of [1,-1])test('Road boxes stay clear of trains, bridges and masts '+dir,()=>{
  const {tracks,plan}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),sites=roadBoxes(c)
  assert.equal(sites.length,10)
  for(const {a,z,kind} of sites){
    const m=(a+z)/2
    assert.ok(!c.tunnel(m)&&!railDecks(c).some(p=>p.z>a-1&&p.a<z+1))
    const boxes=[],sweeps=[],faces=[]
    const b={course:c,kit:{has:()=>true},frame:d=>c.frame(d),coord:(d,x,y)=>({d,x,y}),pole(){},rod(){},
      quad:(key,...p)=>faces.push(p),
      box:(key,d,x,y,w,h)=>boxes.push({x,y,w,h}),
      sweep:(key,u,v,points,color,tile,step,axis,lum,bank,stretch)=>sweeps.push(points.map(([x,y])=>[axis(m)+x*(stretch?.(m)??1),y]))}
    roadBox(b,a-1,z+1)
    const frame=kind==='frame'||kind==='mapped'
    assert.ok(frame?faces.length:boxes.length&&sweeps.length)
    // The loading gauge of both tracks, 3.86 m apart, up to the hanging wires.
    const gap=[-1.9,3.86+1.9]
    for(const q of boxes)assert.ok(q.y-q.h/2>=6.9||q.x+q.w/2<gap[0]||q.x-q.w/2>gap[1],JSON.stringify(q))
    for(const points of sweeps)for(const [x,y] of points)assert.ok(y>=6.9||x<gap[0]||x>gap[1])
    if(frame){
      for(const f of faces){
        const xs=f.slice(0,4).map(p=>p.x),ys=f.slice(0,4).map(p=>p.y)
        assert.ok(Math.min(...ys)>=5.9||Math.max(...xs)<gap[0]||Math.min(...xs)>gap[1])
      }
      // The deck looks up, its soffit down.
      for(const up of [true,false]){
        const flat=faces.filter(f=>f.slice(0,4).every(p=>p.y===f[0].y)&&(up?f[0].y>7.5:f[0].y<7.1))
        assert.ok(flat.length||up&&kind==='mapped')
        for(const f of flat){
          const [A,B,C]=f.slice(0,3).map(v=>c.place(v.d,v.x*c.layoutSign(v.d),v.y)),e=[B.x-A.x,B.z-A.z],g=[C.x-A.x,C.z-A.z]
          assert.equal(e[1]*g[0]-e[0]*g[1]>0,up)
        }
      }
      continue
    }
    // Outward faces look up, whichever way the course runs.
    const tops=faces.filter(f=>f.filter(p=>p.y>7).length===2)
    assert.ok(!faces.length||tops.length===4)
    for(const [p,q,r] of tops){
      const at=v=>c.place(v.d,v.x*c.layoutSign(v.d),v.y)
      const [A,B,C]=[p,q,r].map(at),e=[B.x-A.x,B.y-A.y,B.z-A.z],f=[C.x-A.x,C.y-A.y,C.z-A.z]
      assert.ok(e[2]*f[0]-e[0]*f[2]>0)
    }
  }
})
