import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Clearance} from '../src/scene/clearance.ts'
import {roadGrade} from '../src/scene/road-grade.ts'
import {SeoulLand,bridgeRoads} from '../src/scene/seoul-land.ts'
import {decodeCover} from '../src/seoul/cover.ts'
import {cheongdamRoad} from '../src/scene/cheongdam.ts'
import {banghwaDeck} from '../src/scene/magok.ts'
import {metroDeckLevel} from '../src/scene/seoul-bridges.ts'
import * as T from 'three'
import {Batch} from '../src/scene/geometry.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {mountainPortal} from '../src/scene/mountain-tunnel.ts'
import {gapAt} from '../src/scene/way.ts'

const course={line:{code:'K1'},track:{}}
const flat={ground:()=>10}
const open={floor:()=>-Infinity}
const slope=(r,{a,b})=>Math.abs(a-b)/Math.hypot(r[2]-r[0],r[3]-r[1])
const segment=(x,z,u,v,w=7,bridge=0,lift=0,rise=0)=>[x,z,u,v,w,bridge,1,1,0,42,0,0,0,0,lift,rise]

test('a junction across two streamed cells has one level regardless of tile order or width',()=>{
  const inbound=segment(209,5,248,5,5)
  const deck=segment(248,5,286,5,14,1,38,38)
  const branch=segment(248,5,248,33)
  const original=structuredClone([inbound,deck,branch])
  const roads={'0,0':[inbound,branch],'1,0':[deck]}
  const a=roadGrade(course,{...flat},open,roads)
  const b=roadGrade(course,{...flat},open,Object.create(roads))
  const y=a.profile(inbound).b
  assert.equal(y,b.profile(deck).a)
  assert.equal(y,a.profile(branch).a)
  assert.equal(y,a.profile(deck).a)
  assert.ok(y>=14.08)
  assert.ok(slope(branch,a.profile(branch))<.09)
  assert.deepEqual([inbound,deck,branch],original)
  assert.strictEqual(a.profile(inbound),a.profile(inbound))
})

test('an underpass bounds both endpoints and a plan crossing without a shared node stays separate',()=>{
  const rail=segment(20,5,50,5)
  const exit=segment(50,5,80,5)
  const high=segment(35,-15,35,23,14,1,38,38)
  const grade=roadGrade(course,{ground:x=>x>74?15:10},{floor:(x,z,w)=>x===35&&w===7?20:-Infinity},
    {'0,0':[rail,exit,high]})
  assert.ok(grade.profile(rail).b<=20-9.1+1e-9)
  assert.equal(grade.profile(exit).a,grade.profile(rail).b)
  assert.ok(grade.profile(high).a>grade.profile(rail).a+3)
})

test('a mapped bridge clears the railway and spreads the lift outside its footprint',()=>{
  const rows=[segment(0,0,30,0),segment(30,0,60,0,12,1,38,38),segment(60,0,90,0)]
  const grade=roadGrade(course,flat,{floor:x=>x===45?19:-Infinity},{'0,0':rows})
  const [approach,deck,exit]=rows.map(r=>grade.profile(r))
  assert.ok(Math.min(deck.a,deck.b)>19.7)
  assert.equal(approach.b,deck.a)
  assert.equal(deck.b,exit.a)
  assert.ok(slope(rows[0],approach)<.09&&slope(rows[2],exit)<.09)
})

test('a steep crest is cut into the terrain on both sides of a 1024 m block seam',()=>{
  const land={roadBase:x=>x===1024?46:10,ground:()=>assert.fail('recursive cut')}
  const roads={'4,0':[segment(992,32,1024,32),segment(1024,32,1056,32)]}
  const grade=roadGrade(course,land,open,roads)
  const crest=grade.cut(1024,32,46)
  const [left,right]=roads['4,0'].map(row=>grade.profile(row))
  assert.equal(left.b,right.a)
  assert.ok(crest<left.b&&left.b<46)
  assert.ok(slope(roads['4,0'][0],left)<.09)
  assert.ok(slope(roads['4,0'][1],right)<.09)
  grade.cut(992,32,10)
  assert.equal(grade.cut(1024,32,46),crest)
})

test('clearance and grading remain course specific when the map is shared',()=>{
  const [x,z]=[-13417,-2426]
  const row=[x,z,x+22,z-22,12,1,3,0,1,12,0,0,0,0,38,38]
  const roads={'-54,-10':[row]}
  const runway=roadGrade({line:{code:'Ke'},track:{}},flat,open,roads)
  const deck=banghwaDeck(row)
  assert.equal(runway.profile(row).a,deck.y)
  assert.equal(runway.profile(row).b,deck.end)
  const generic=roadGrade(course,{...flat},open,roads)
  assert.ok(generic.profile(row).a<15)
})

const bytes=name=>gunzipSync(readFileSync('public/data/seoul-'+name+'.bin'))
const [source]=JSON.parse(bytes('streets'))
const raster=JSON.parse(bytes('dem')),cover=decodeCover(Uint8Array.from(bytes('cover')).buffer)
test('both ends of the Maseok lane meet mapped streets, with an open curb at Gyeongchun-ro',()=>{
  const roads=[]
  for(let i=123;i<=126;i++)for(let j=-43;j<=-39;j++)roads.push(...source[i+','+j]??[])
  for(const [x,z] of [[31119,-10138],[31216,-10246],[31115,-9950],[31084,-9760]]){
    const arms=roads.filter(r=>r[0]===x&&r[1]===z||r[2]===x&&r[3]===z)
    assert.ok(arms.length>=3,'missing branch at '+x+','+z)
    if(x===31084)for(const r of arms)if(r[4]>=6)assert.ok(r[r[0]===x?16:17]>=25)
  }
})
function scene(code,dir){
  const {plan,tracks}=departure(db,code,0,dir)
  const c=new Course(plan.line,dir,tracks),clearance=new Clearance(c)
  const roads=bridgeRoads(c,source),land=new SeoulLand({},c,{},clearance)
  Object.assign(land,{roads,raster,cover})
  land.shapeTerrain()
  const grade=roadGrade(c,land,clearance,roads)
  land.roadSurface=grade
  return {c,land,roads,grade,find:(x,z)=>{
    for(let i=Math.floor(x/250)-1;i<=Math.floor(x/250)+1;i++)
      for(let j=Math.floor(z/250)-1;j<=Math.floor(z/250)+1;j++){
        const row=roads[i+','+j]?.find(r=>r[0]===x&&r[1]===z)
        if(row)return row
      }
    assert.fail('unmapped road at '+x+','+z)
  }}
}

for(const dir of [1,-1]){
  test('Noryangjin, Ichon, Guro and Yeongdeungpo approaches meet the graded carriageways '+dir,()=>{
    const {grade,find}=scene('K1',dir)
    for(const [x,z] of [[-2996,5627],[-2816,5725],[-1716,4629],[-8047,6723],[-6141,5804]]){
      const row=find(x,z),level=grade.profile(row)
      assert.ok(slope(row,level)<.09,x+','+z)
      assert.ok(slope(row,level)<slope(row,grade.original(row)))
    }
    const deck=grade.profile(find(-2917,5709))
    assert.ok(deck.overpass&&Math.min(deck.a,deck.b)>deck.roof+1.63)
  })
  test('Cheongdam central deck stays at its mapped separation above Line 7 '+dir,()=>{
    const {c,grade,find}=scene('K7',dir)
    const row=find(7732,4103),p=grade.profile(row)
    assert.ok(p.upper)
    assert.ok(Math.abs(p.a-cheongdamRoad(c,row,row[0],row[1],0))<1e-6)
  })
  test('Pyeongnae-Hopyeong and Maseok hillside roads clear the cut terrain '+dir,()=>{
    const {grade,land,find,c}=scene('Kf',dir)
    for(const [x,z] of [[24655,-9788],[30961,-10259]]){
      const row=find(x,z)
      const [,,u,v,w]=row
      const {a,b}=grade.profile(row)
      assert.ok(slope(row,{a,b})<.09)
      for(let step=0;step<=8;step++)for(const side of [-1,0,1]){
        const t=step/8,r=side*w*.5/Math.hypot(u-x,v-z)
        const y=land.ground(x+t*(u-x)-r*(v-z),z+t*(v-z)+r*(u-x))
        assert.ok(y<a+t*(b-a),'buried at '+[x,z,step,side])
      }
    }
    // OSM 1227652835 goes over the tunnel. Check the actual portal
    // triangles as well as the DEM across the full width of the lane.
    const [d]=c.track.zones.find(([s])=>{
      const p=c.frame(s)
      return Math.hypot(p.x-31167,p.z+10131)<10
    })
    vergeLand.set(c,land)
    const material=new T.MeshBasicMaterial({side:T.DoubleSide})
    const hill=new Batch(c,{material:()=>material})
    hill.add=()=>{}
    mountainPortal(hill,d,gapAt(c,d),false)
    hill.finish()
    const ray=new T.Raycaster()
    for(const [x,z] of [[31116,-10069],[31118,-10086],[31119,-10112],[31119,-10138]]){
      const row=find(x,z)
      const [,,u,v,w]=row
      const {a,b,roof}=grade.profile(row)
      if(z===-10086)assert.ok(Number.isFinite(roof)&&Math.min(a,b)>roof+3.5)
      assert.ok(slope(row,{a,b})<.071)
      for(let step=0;step<=12;step++)for(const side of [-1,0,1]){
        const t=step/12,r=side*w*.5/Math.hypot(u-x,v-z)
        const px=x+t*(u-x)-r*(v-z),pz=z+t*(v-z)+r*(u-x),y=a+t*(b-a)
        assert.ok(land.ground(px,pz)<y)
        ray.set(new T.Vector3(px,130,pz),new T.Vector3(0,-1,0))
        const earth=ray.intersectObject(hill.group)[0]
        assert.ok(!earth||earth.point.y<y,'slope buries lane at '+[px,pz])
      }
    }
    hill.dispose()
    material.dispose()
  })
  test('Sinnae hillside crest and the road above the Gyeongchun tunnel '+dir,()=>{
    const {grade,land,find}=scene('Kf',dir)
    const crest=find(11609,-6241)
    assert.ok(slope(crest,grade.original(crest))>.4)
    assert.ok(slope(crest,grade.profile(crest))<.116)
    for(const [x,z] of [[11437,-6158],[11412,-6131],[11386,-6103]]){
      const row=find(x,z),{a,b,roof}=grade.profile(row)
      assert.ok(Number.isFinite(roof)&&Math.min(a,b)>=roof+5.6)
      assert.ok((a+b)/2>land.ground((x+row[2])/2,(z+row[3])/2))
    }
  })
  test('Jamsil, Dongho and Dongjak approaches reach the metro bridge road deck '+dir,()=>{
    for(const code of ['K2','K3','K4']){
      const {c,roads,grade}=scene(code,dir)
      let count=0
      for(const rows of Object.values(roads))for(const r of rows)for(const i of [0,2]){
        const y=metroDeckLevel(c,r,r[i],r[i+1])
        if(y===undefined)continue
        const p=grade.profile(r)
        assert.equal(i?p.b:p.a,y)
        assert.ok(slope(r,p)<.12)
        count++
      }
      assert.equal(count,4,code)
    }
  })
}
