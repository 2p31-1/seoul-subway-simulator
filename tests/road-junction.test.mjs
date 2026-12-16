import {oksuApproachRoads} from '../src/scene/gyeongwon-road.ts'
import {test} from 'node:test'
import assert from 'node:assert/strict'
import {campusLinks,campusNetwork,campusSurface,campusVerge} from '../src/scene/campus.ts'
import {led} from '../src/scene/street-finish.ts'
import {markingRange} from '../src/scene/road-junction.ts'
import ways from '../public/data/seoul-campus.json' with {type:'json'}

test('a branch across streamed cells trims the kerbs, through paint and arrows',()=>{
  const road=[210,10,249,10,7,0,1,1,0],other=[249,10,285,10,7,0,1,1,0]
  const branch=[249,10,265,26,12,0,2,2,0]
  const network={'0,0':[road],'1,0':[branch,other]}
  assert.ok(markingRange(network,road).to<31)
  assert.ok(markingRange(network,other).from>13)
  assert.ok(markingRange(network,branch).from>10)
  assert.equal(markingRange({'0,0':[road],'1,0':[other]},road).to,39)
  assert.equal(markingRange({'0,0':[road],'1,0':[other,[249,10,265,26,12,1,2,2,0]]},road).to,39)
})

test('campus paths add no traffic lanes and avoid existing parallel public roads',()=>{
  const street=[20,10,50,10,14,0,2,2,0],source={'0,0':[street]}
  const result=campusNetwork(source,[[1,'service',4.5,20,10,50,10],[2,'footway',2,35,10,35,30],[3,'service',4,35,30,47,30]])
  assert.equal(result['0,0'].length,3)
  assert.equal(source['0,0'].length,1)
  const [,walk,drive]=result['0,0']
  assert.ok(campusLinks.has(walk)&&campusLinks.has(drive))
  assert.deepEqual(walk.slice(4,8),[2,0,0,0])
  assert.deepEqual(drive.slice(4,8),[4,0,1,1])
})

test('an oblique campus path breaks at a terrain ridge without an elevated slab',()=>{
  let count=0
  const ground=(x,z)=>Math.abs(x+z-32)
  const batch={add(geometry,material,matrix){
    const p=geometry.attributes.position
    let x=0,y=0,z=0
    for(let i=0;i<3;i++){
      const e=matrix.elements
      x+=e[12]+e[0]*p.getX(i)+e[8]*p.getZ(i)
      y+=e[13]+e[1]*p.getX(i)+e[9]*p.getZ(i)
      z+=e[14]+e[2]*p.getX(i)+e[10]*p.getZ(i)
    }
    assert.ok(Math.abs(y/3-ground(x/3,z/3)-.115)<.0001)
    count++
  }}
  campusSurface(batch,[10,10,21,21,2,0,0,0,0],{ground},{floor:()=>-Infinity})
  assert.ok(count>=4)
})

test('mapped Hanyang and Kyung Hee grounds contain both pedestrian and motor access',()=>{
  for(const [x,z] of [[6010,1030],[6650,-3360]]){
    const local=ways.filter(r=>Math.hypot(r[3]-x,r[4]-z)<500)
    assert.ok(local.some(r=>r[1]==='service'))
    assert.ok(local.some(r=>r[1]==='footway'))
  }
})

test('Oksu overlay preserves unrelated Seobinggo roads and campus updates leave source cells untouched',()=>{
  const links=[[1089,5085,1121,5088,14,0,2,2,0]]
  const local=[[25,5,48,5,7,0,1,1,0]]
  const source={'4,20':links,'0,0':local}
  const result=oksuApproachRoads(campusNetwork(source,[[1,'unclassified',5,25,5,48,5]]))
  assert.equal(result['4,20'],links)
  assert.equal(result['0,0'][0][4],5)
  assert.equal(local[0][4],7)
})

test('Mapped outdoor stairs join footways without creating a vehicle lane',()=>{
  const rows=campusNetwork({},[[1,'footway',2,0,0,10,0],[2,'steps',2,10,0,16,0]])['0,0']
  assert.equal(rows.length,2)
  const stair=rows[1]
  assert.equal(stair[6]+stair[7],0)
  assert.deepEqual(rows[0].slice(2,4),stair.slice(0,2))
  const treads=[]
  campusSurface({block:(_,x,y)=>treads.push([x,y]),rod(){}},stair,{ground:x=>x*.3},{floor:()=>-Infinity})
  assert.ok(treads.length>10)
  assert.ok(treads.slice(1).every(([x,y],i)=>x>treads[i][0]&&y>treads[i][1]))
})

test('campus lamps stay off the path and their light follows the hillside',()=>{
  const ground=(x,z)=>.1*x+.2*z
  const land={ground,railPierClear:()=>true,water:()=>false,onTrack:()=>false}
  const pools=[],posts=[]
  const street={course:{line:{code:'K2'}},kit:{has:key=>key===led},rod:(_,p)=>posts.push(p),block(){},
    add:(_,key,m)=>pools.push(m.elements)}
  const row=[5,5,17,21,2,0,0,0,0]
  const draw=()=>campusVerge(street,street,row,land,{floor:()=>-Infinity})
  draw()
  assert.equal(posts.length,1)
  assert.ok(Math.hypot(posts[0].x-11,posts[0].z-13)>1)
  const [e]=pools
  assert.ok(Math.abs(e[13]-ground(e[12],e[14])-.143)<1e-6)
  for(const i of [0,8])assert.ok(Math.abs(e[i+1]-ground(e[i],e[i+2]))<1e-6)
  land.railPierClear=()=>false
  draw()
  assert.equal(pools.length,1)
})

test('stairs crossing a terrain cell sit on both edges of a side slope with paired rails',()=>{
  const [row]=campusNetwork({},[[1,'steps',2,28,10,36,10]])['0,0']
  const ground=(x,z)=>.2*x+.4*z,rails=[]
  const batch={
    block(_,x,y,z,w,h,l){
      assert.ok(y+h/2>ground(x+l/2,z+w/2))
      assert.ok(y-h/2<ground(x-l/2,z-w/2))
    },
    rod(_,a,b){if(a.x!==b.x)rails.push([a,b])}
  }
  campusSurface(batch,row,{ground},{floor:()=>-Infinity})
  assert.deepEqual(new Set(rails.map(([a])=>a.z)),new Set([9.1,10.9]))
  assert.ok(rails.every(([a,b])=>a.z===b.z&&b.y>a.y))
  campusSurface({block:assert.fail,rod:assert.fail},row,{ground},{floor:()=>12})
})

test('An angled walk shares both corner vertices and a map-space finish across the seam',()=>{
  for(const sign of [-1,1]){
    const [a,b]=campusNetwork({},[[1,'footway',2,5,15,15,15,15,15+10*sign]])['0,0']
    const corners=row=>{
      const pairs=new Set()
      campusSurface({add:(shape,key,mat)=>{
        const pos=shape.attributes.position,e=mat.elements
        for(let i=0;i<3;i++){
          assert.ok(shape.attributes.uv.getX(i)<0)
          const x=e[12]+e[0]*pos.getX(i)+e[8]*pos.getZ(i)
          const z=e[14]+e[2]*pos.getX(i)+e[10]*pos.getZ(i)
          pairs.add(x+','+z)
        }
      }},row,{ground:()=>0},{floor:()=>-Infinity})
      return pairs
    }
    const shared=corners(a).intersection(corners(b))
    assert.deepEqual(shared,new Set(['14,'+(15+sign),'16,'+(15-sign)]))
  }
})
