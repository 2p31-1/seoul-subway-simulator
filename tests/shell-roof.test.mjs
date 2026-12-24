import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import entries from '../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import form from '../native/metal/src/port/data/exit-form.json' with {type:'json'}
import {shellHeight,shellNet,shellRoof,shellTrunks} from '../src/scene/stations/shell-roof.ts'

test('The glass net of Jinjeop clears the stairs, the walk and the streets',()=>{
  assert.deepEqual(form.shell,['진접/2'])
  const e=entries.find(q=>q.station==='진접'&&q.exit==='2'),net=shellNet().flat()
  assert.ok(!form.slope.includes('진접/2')&&!form.cap.includes('진접/2')&&!form.pier.includes('진접/2'))
  // It covers the whole well and nobody has to duck.
  const u=net.map(n=>n.u),v=net.map(n=>n.v)
  assert.ok(Math.min(...u)<-e.width/2-3&&Math.max(...u)>e.width/2+3&&Math.min(...v)<-e.length/2-2&&Math.max(...v)>e.length/2+2)
  for(const n of net)assert.ok(shellHeight(n.u,n.v)>2.7&&shellHeight(n.u,n.v)<5.7,JSON.stringify(n))
  for(const [x,z] of shellTrunks)assert.ok(Math.abs(x)>e.width/2+1.4||Math.abs(z)>e.length/2+1.4)
  // Map streets, seen from the exit.
  const [roads]=JSON.parse(gunzipSync(readFileSync('public/data/seoul-streets.bin'))),c=Math.cos(e.yaw),s=Math.sin(e.yaw)
  const local=(x,z)=>[(x-e.x)*c-(z-e.z)*s,(x-e.x)*s+(z-e.z)*c]
  const near=Object.values(roads).flat().filter(r=>Math.hypot(r[0]-e.x,r[1]-e.z)<60).map(r=>[...local(r[0],r[1]),...local(r[2],r[3]),r[4]])
  assert.ok(near.length>3)
  for(const n of net)for(const [a,b,p,q,w] of near){
    const l=(p-a)**2+(q-b)**2,t=Math.max(0,Math.min(1,((n.u-a)*(p-a)+(n.v-b)*(q-b))/l))
    assert.ok(Math.hypot(n.u-a-t*(p-a),n.v-b-t*(q-b))>w/2+.5,'over a street '+n.u+' '+n.v)
  }
  let rods=0,panes=0
  const b={rod(_k,p,q){rods++;assert.ok(p.distanceTo(q)>.05&&[...p,...q].every(Number.isFinite))},quad(){panes++}}
  shellRoof(b,{point:(x,h,z)=>new T.Vector3(x,h,z),box(){},ground:()=>0})
  assert.ok(rods>120&&rods<420&&panes>60,rods+' '+panes)
})
