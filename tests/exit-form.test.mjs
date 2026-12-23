import {test} from 'node:test'
import assert from 'node:assert/strict'
import entries from '../src/seoul/subway-entrances.json' with {type:'json'}
import form from '../src/seoul/exit-form.json' with {type:'json'}
import {exitForm,lanes} from '../src/scene/stations/exit-form.ts'
import {subwayEntrances} from '../src/scene/subway-entrances.ts'

const byId=new Map(entries.map(e=>[e.station+'/'+e.exit,e]))

test('Exit forms name existing exits and suit their roofs',()=>{
  const {steps,glaze,mouth,beak,poleSide,...sets}=form
  for(const [id,row] of Object.entries(mouth)){
    assert.ok(byId.get(id)?.length>=6&&!byId.get(id).above,'mouth '+id)
    assert.match(row,/^(s*e+s*e*|ss)$/)
  }
  for(const [id,colors] of Object.entries(glaze)){
    assert.ok(['glass','arch'].includes(byId.get(id)?.roof),'glaze '+id)
    assert.ok(colors.length>0&&colors.length<3&&colors.every(c=>/^#[0-9a-f]{6}$/.test(c)),id)
  }
  for(const id of form.visor)assert.equal(byId.get(id).roof,'glass',id)
  for(const [id,n] of Object.entries(steps)){
    assert.ok(byId.has(id)&&Number.isInteger(n)&&n>0&&n<=4,id)
    // The landing and its steps need room before the next map footprint.
    assert.ok(byId.get(id).apron[2]>=.5+.12*(n-1),'steps '+id)
  }
  for(const [key,list] of Object.entries(sets)){
    assert.equal(new Set(list).size,list.length,key)
    for(const id of list)assert.ok(byId.has(id),key+' '+id)
  }
  assert.ok(!form.teal.some(id=>form.black.includes(id)))
  assert.ok(!form.blue.some(id=>form.black.includes(id)||form.teal.includes(id)))
  for(const id of form.slope)assert.ok(['glass','arch'].includes(byId.get(id).roof),id)
  for(const id of form.cap)assert.equal(byId.get(id).roof,'slab',id)
  for(const id of form.pier)assert.ok(['slab','glass'].includes(byId.get(id).roof)&&!form.cap.includes(id)&&!form.slope.includes(id),id)
  for(const id of form.flare)assert.ok(byId.get(id).roof==='slab'&&!form.cap.includes(id)&&!form.pier.includes(id),id)
  for(const id of form.bow)assert.ok(form.slope.includes(id),id)
  for(const id of form.city)assert.ok(form.slope.includes(id)&&!form.bow.includes(id)&&!(id in form.glaze),id)
  for(const [id,side] of Object.entries(beak)){
    assert.ok(form.city.includes(id)&&['left','right'].includes(side),id)
    assert.ok(byId.get(id).apron[2]>.7,id)
  }
  for(const [id,side] of Object.entries(poleSide)){
    assert.ok(form.teal.includes(id)||form.black.includes(id)||form.blue.includes(id),id)
    assert.ok(byId.get(id).apron[side==='left'?1:0]>=.95,'pole '+id)
  }
  // A solid lattice roof or a half barrel replaces the plain canopy.
  assert.ok(form.gable.every(id=>form.truss.includes(id))&&form.fan.every(id=>form.bow.includes(id)))
  for(const id of [...form.truss,...form.barrel])assert.ok(['glass','arch'].includes(byId.get(id).roof)&&!form.slope.includes(id)&&!form.cap.includes(id)&&!form.pier.includes(id),id)
  assert.ok(!form.round.some(id=>form.iron.includes(id)))
  for(const id of [...form.stone,...form.iron,...form.round])assert.ok(byId.get(id).roof==='open'||form.stone.includes(id)&&['slab','arch'].includes(byId.get(id).roof),id)
})

test('Exit pillars, posts and railings stay on the free ground around the stairs',()=>{
  for(const e of entries){
    if(!Object.values(exitForm(e)).some(Boolean))continue
    const s=Math.sin(e.yaw),c=Math.cos(e.yaw),[left,right,ahead,rear]=e.apron
    const inside=(x,z,r)=>{
      const dx=x-e.x,dz=z-e.z,u=c*dx-s*dz,v=s*dx+c*dz
      assert.ok(u>=-e.width/2-left-.2-r&&u<=e.width/2+right+.2+r,e.station+e.exit+' u '+u)
      assert.ok(v>=-e.length/2-ahead-.4-r&&v<=e.length/2+rear+.1+r,e.station+e.exit+' v '+v)
    }
    const point=p=>{inside(p.x,p.z,0);assert.ok(p.y>-1&&p.y<5)}
    const batch={kit:{has:()=>true},ownSign(){},block(_k,x,_y,z){inside(x,z,0)},rod(_k,a,b){point(a);point(b)},quad(_k,a,b,c,d){[a,b,c,d].forEach(point)}}
    // Only this exit: neighbours share the tile and have their own limits.
    const others=entries.filter(o=>o!==e&&Math.floor(o.x/176)===Math.floor(e.x/176)&&Math.floor(o.z/176)===Math.floor(e.z/176))
    const near=(x,z)=>others.some(o=>Math.hypot(o.x-x,o.z-z)<.01)
    subwayEntrances(batch,{ground:()=>0,onTrack:near},Math.floor(e.x/176)+','+Math.floor(e.z/176))
  }
})

test('Escalators and stairs share the mouth of an exit without overlap',()=>{
  assert.deepEqual(lanes(3.16).map(l=>[l.kind,l.u,+l.width.toFixed(2)]),[['s',0,2.67]])
  for(const [id,row] of Object.entries(form.mouth)){
    const {width}=byId.get(id),list=lanes(width,row)
    assert.equal(list.map(l=>l.kind).join(''),row)
    let left=width/2-.3
    for(const l of list){
      // An escalator with its balustrades, or room for two people on stairs.
      assert.ok(l.width>1.1,id+' '+l.width)
      assert.ok(l.u+l.width/2<=left+1e-9,id)
      left=l.u-l.width/2
    }
    assert.ok(left>=-width/2+.3,id)
  }
})
