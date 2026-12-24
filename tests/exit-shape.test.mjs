import {test} from 'node:test'
import assert from 'node:assert/strict'
import entries from '../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import rows from '../native/metal/src/port/data/exit-shape.json' with {type:'json'}
import {exitForm,riser} from '../src/scene/stations/exit-form.ts'
import {exitShape} from '../src/scene/exit-shape.ts'
import {subwayEntrances} from '../src/scene/subway-entrances.ts'

test('Exit shapes name existing exits, one roof and one pillar each',()=>{
  const ids=new Set(entries.map(e=>e.station+'/'+e.exit))
  for(const kinds of [['portal','wedge','gate','curve','slope','hood','ramp','egg','vault','dome','tube','shell','court','ring'],['teal','black','blue','grey','amber','sky','aqua','plum','slate'],['stone'],['arm'],['pale'],['level'],['bow']]){
    const seen=new Set()
    for(const kind of kinds)for(const row of rows[kind]??[]){
      const [station,...exits]=row.split(' ')
      assert.ok(exits.length,row)
      for(const n of exits){
        const id=station+'/'+n
        assert.ok(ids.has(id),kind+' '+id);assert.ok(!seen.has(id),kind+' '+id);seen.add(id)
      }
    }
  }
})

test('Canopies stay over free ground and clear of heads',()=>{
  const kinds=new Set()
  for(const e of entries){
    const {shape}=exitShape(e)
    kinds.add(shape)
    if(shape==='plain')continue
    const s=Math.sin(e.yaw),c=Math.cos(e.yaw),[left,right,ahead,rear]=e.apron
    const local=(x,z)=>{const dx=x-e.x,dz=z-e.z;return [c*dx-s*dz,s*dx+c*dz]}
    const inside=(x,z)=>{
      const [u,v]=local(x,z),id=e.station+e.exit+' '+shape
      assert.ok(u>=-e.width/2-left-.21&&u<=e.width/2+right+.21,id+' u '+u)
      assert.ok(v>=-e.length/2-ahead-.45&&v<=e.length/2+rear+.15,id+' v '+v)
    }
    // The dome stands on a lawn of its own, wider than the measured pavement.
    // The raised ring at Gurae stands on a square without a map outline.
    const dome=[...rows.dome,...rows.ring].includes(e.station+' '+e.exit)
    const point=p=>{if(!dome)inside(p.x,p.z)}
    const batch={kit:{has:()=>true},ownSign(){},rod(_k,a,b){point(a);point(b)},quad(_k,...p){p.slice(0,4).forEach(point)},
      block(_k,x,y,z,w,h,l){
        if(!dome)inside(x,z)
        const [u,v]=local(x,z)
        // Nothing hangs into the way over the mouth. The floor is at .12
        // or up to seven steps higher.
        const low=y-h/2-Math.max(0,exitForm(e).steps*riser-.12)
        if(low>1&&Math.abs(u)<.3&&v<0)assert.ok(low>2.05,[e.station,e.exit,shape,e.width,_k,u,v,y,w,h,l].join(' '))
      }}
    const others=entries.filter(o=>o!==e&&Math.floor(o.x/176)===Math.floor(e.x/176)&&Math.floor(o.z/176)===Math.floor(e.z/176))
    subwayEntrances(batch,{ground:()=>0,onTrack:(x,z)=>others.some(o=>Math.hypot(o.x-x,o.z-z)<.01)},Math.floor(e.x/176)+','+Math.floor(e.z/176))
  }
  assert.deepEqual(kinds,new Set(['plain','portal','wedge','gate','curve','slope','hood','ramp']))
})
