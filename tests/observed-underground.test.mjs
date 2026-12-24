import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {paintWall,wallPattern} from '../src/scene/stations/wall-patterns.ts'
import {Station} from '../src/scene/station.ts'
import {hallHoles} from '../src/scene/concourse.ts'

function platform(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(p=>p.stop.code===id)
  const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
  const model=new Station(c,kit,st,{},null,{})
  const solids=[],sweeps=[],b=model.batch
  b.add=b.rod=b.quad=()=>{}
  b.pole=(key,d,x,y,r,h,color)=>solids.push({shape:'round',key,d,x,y,w:2*r,h,color})
  b.place=(shape,key,d,x,y,w,h,l,color)=>solids.push({shape:key==='post-tile-flat'?'square':'round',key,d,x,y,w,h,color})
  b.box=(key,d,x,y,w,h,l,color)=>solids.push({shape:'square',key,d,x,y,w,h,l,color})
  // Tiled posts carry their size in their own shape.
  b.place=(shape,key,d,x,y,w,h,l,color)=>solids.push({shape:key==='post-tile'?'round':'square',key,d,x,y,w,h,l,color})
  b.sweep=(key,a,z,points,color)=>sweeps.push({key,a,z,points,color})
  model.platform()
  if(!model.outdoor){
    model.furniture()
    model.canopy()
  }
  return {model,solids,sweeps}
}

for(const dir of [1,-1]){
  test('surveyed posts, finishes and fixtures follow each platform in direction '+dir,()=>{
    for(const [route,id,light] of [
      ['K1','126','disc'],['K1','129','line'],['K2','216','cross'],['K2','218','cross'],['K2','219','panel']
    ]){
      const {model,solids,sweeps}=platform(route,id,dir)
      const {survey,aprons,y,floor}=model
      assert.equal(survey.lights,light)
      if(survey.floor!=null)assert.ok(sweeps.some(s=>s.key===(model.finish.floor?'line2-'+model.finish.floor:'paving')&&s.color===survey.floor))
      const tile=wallPattern(route,id,0)?.tile??survey.tile
      if(tile!=null)assert.ok(sweeps.some(s=>s.color===tile))
      if(survey.postColor!=null){
        // On Line 2 the posts end at the low ceiling.
        const shaft=/^K2/.test(route)&&model.form?.ceiling==='flat'?Math.min(y-floor,model.form.height+.06):y-floor
        const posts=solids.filter(p=>/^(base|steel|post-tile)/.test(p.key)&&p.h===shaft&&p.color===survey.postColor)
        assert.ok(posts.length>0)
        assert.ok(posts.every(p=>p.shape===(survey.round?'round':'square')))
      }
      // A lower ceiling read from photographs brings its own lights, and slats where it has any.
      const form=model.form
      if(form?.ceiling){
        if(form.grille!=null)assert.ok([...sweeps,...solids].some(s=>s.color===form.grille),`${id} grille`)
        assert.ok(solids.some(p=>p.key==='lamp'&&p.y<floor+form.height)||sweeps.some(s=>s.key==='lamp'),`${id} lamps`)
        continue
      }
      const slats=sweeps.filter(s=>s.key==='base'&&s.points[0][1]===y+.19)
      const grid=solids.filter(p=>p.key==='base'&&p.y===y+.11)
      assert.equal(slats.length>0,!!(survey.louver||survey.mesh))
      assert.equal(grid.length>0,!!survey.mesh)
      const lamps=solids.filter(p=>p.key==='lamp'&&p.y===y-.26)
      assert.ok(lamps.length)
      for(const {shape,w,l,x} of lamps){
        assert.ok(aprons.some(p=>x-w/2>=p.left&&x+w/2<=p.right))
        assert.equal(shape==='round'?'disc':w===l?'panel':w>l?'cross':'line',light)
      }
    }
  })
  test('Dangsan keeps the slab continuous between its outside stairs in direction '+dir,()=>{
    const {model,sweeps}=platform('K2','237',dir)
    const floor=sweeps.filter(s=>s.key==='dangsan-floor')
    for(const {points} of floor)for(let i=1;i<points.length;i++)assert.ok(points[i][0]>=points[i-1][0])
    assert.equal(sweeps.filter(s=>s.key==='ribs').length,2)
    assert.equal(floor.length,2)
    for(const {left,right} of model.aprons){
      assert.ok(floor.some(s=>s.a===model.a&&s.z===model.z&&s.points[0][0]===left&&s.points.at(-1)[0]===right))
      assert.ok(sweeps.some(s=>s.key==='cement'&&s.a===model.a&&s.z===model.z&&
        s.points[0][0]===left&&s.points.some(([x,y])=>x===right&&y===-1.36)))
    }
  })
}

test('the navy stripes of Gangnam close up towards both platform ends and stay on the wall',()=>{
  const pattern=wallPattern('K2','222',1),quads=[]
  const b={coord:(d,x,y)=>({d,x,y}),quad:(_key,p,q,r,s)=>quads.push([p,q,r,s]),sweep(){throw Error('no sweep')}}
  paintWall(b,pattern,{a:-102,z:102,x:-3,sign:1,floor:1.124,top:4.2,centre:0,half:102,dir:1,wall:pattern.wall,light:()=>1,shade:[[0,1],[5,1]]})
  for(const q of quads)for(const p of q)assert.ok(p.d>=-102&&p.d<=102&&p.y<=4.2)
  const navy=(from,to)=>{
    let sum=0
    for(const [p,q] of quads)if(Math.abs(p.y+.36)<1e-9)sum+=Math.max(0,Math.min(q.d,to)-Math.max(p.d,from))
    return sum/(to-from)
  }
  for(const s of [-1,1]){
    const at=(u,v)=>s<0?navy(-v,-u):navy(u,v)
    assert.ok(at(98,102)>.85,'navy at the end')
    assert.ok(at(98,102)>at(93,97)&&at(93,97)>at(87,91),'fades inwards')
  }
  assert.ok(navy(-70,70)<.12&&navy(-70,70)>.02)
})

test('Line 1 pipes stay under the bare slab, clear of the lights, the doors and the stairs',()=>{
  let checked=0
  for(const dir of [1,-1])for(const id of ['124','125','130','131','133']){
    const {model,sweeps}=platform('K1',id,dir),{y,aprons,hall}=model
    const pipes=sweeps.filter(s=>s.key==='paint'&&Math.min(...s.points.map(p=>p[1]))>y-.36&&Math.max(...s.points.map(p=>p[1]))<y+.05)
    assert.ok(pipes.length>=5,id)
    assert.ok(!sweeps.some(s=>s.key==='ceiling-panel'))
    for(const {a,z,points} of pipes){
      const l=Math.min(...points.map(p=>p[0])),r=Math.max(...points.map(p=>p[0]))
      assert.ok(aprons.some(p=>l>p.left+(p.fence<0?0:.55)&&r<p.right-(p.fence>0?0:.55)),id+' '+l)
      for(const [u,v] of hall?hallHoles(hall):[]){
        checked++
        assert.ok(z<=hall.well[0]||a>=hall.well[1]||r<=u||l>=v,id+' over the stairs')
      }
    }
  }
  assert.ok(checked>50)
})
