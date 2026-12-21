import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {belowConcourse,openStation} from '../src/scene/openStation.ts'
import {oksuCut,oksuMapped} from '../src/scene/oksu-station.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {gapAt} from '../src/scene/way.ts'
import {spans} from '../src/scene/bridges.ts'
import {supports} from '../src/scene/catenary.ts'

const labels={waiting:'waiting',daiso:'daiso',office:'office',yongsanTransfer:'transfer',exit:'exit',led:'led',platform:'platform',pole:'pole',farPlatform:'other-platform',nameFor:far=>far?'far':'near'}
const courses=new Map()
function scene(key,dir){
  const id=key+dir
  if(!courses.has(id)){
    const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
    courses.set(id,new Course(plan.line,dir,tracks))
  }
  const c=courses.get(id),st=c.stations.find(s=>s.stop.name==='옥수')
  const gap=gapAt(c,st.d),e=st.edge
  const aprons=[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const kit=new Map()
  kit.keep=x=>x
  const b=new Batch(c,kit)
  const boxes=[],faces=[],sweeps=[],members=[]
  const box=b.box.bind(b)
  b.box=(...args)=>{
    boxes.push(args)
    if(args[0]==='column')box(...args)
  }
  b.face=(...args)=>faces.push(args)
  b.sweep=(...args)=>sweeps.push(args)
  b.add=(_,key,matrix,color)=>members.push({key,color,m:matrix.elements.slice()})
  const render=()=>openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
  return {c,st,gap,boxes,faces,sweeps,members,render,kit}
}

function crossing({c,st}){
  let best=Infinity,point
  for(let offset=-130;offset<250;offset+=.25){
    const d=st.d+offset*c.dir,p=c.place(d,c.layoutSign(d)*gapAt(c,d)/2)
    const error=Math.hypot(p.x-3564.5,p.z-2859.5)
    if(error<best){best=error;point={...p,d,offset,error}}
  }
  return point
}

test('Oksu mainline barrel fits below the Line 3 deck in both directions',()=>{
  for(const dir of [1,-1]){
    const metro=scene('K3',dir),main=scene('Kc',dir)
    const top=crossing(metro),low=crossing(main)
    assert.ok(top.error<1.5&&low.error<1.5)
    assert.ok(spans(metro.c).some(s=>s.a<=top.d&&s.b>=top.d))
    assert.ok(Math.abs(low.offset)<main.st.half&&top.offset>metro.st.half)
    assert.ok(top.y-1.71>low.y+8.55)
    assert.equal(main.st.half,110)
    assert.equal(main.st.width,7.1)
    assert.equal(metro.st.width,4.1)
    assert.equal(main.st.platform,dir>0?'1':'2')
    for(let d=main.st.d-1400;d<main.st.d+1600;d+=2)assert.ok(Math.abs(main.c.grade(d))<=.03)
  }
})

test('Oksu platforms have distinct roof trusses, wall and column signs, stairs and recessed wire mounts',()=>{
  for(const key of ['K3','Kc'])for(const dir of [1,-1]){
    const {c,st,boxes,faces,sweeps,members,render,kit}=scene(key,dir)
    const upper=key==='K3'
    render()
    assert.equal(belowConcourse(st),upper)
    assert.ok(kit.get('oksu-polycarbonate').transparent)
    const texture=kit.get(upper?'oksu-mosaic':'oksu-web').map.image.data
    assert.equal(texture.some((v,i)=>i%4===3&&!v),!upper)
    assert.ok(members.some(m=>m.color===(upper?0xca642e:0x659147)))
    assert.ok(members.every(({m})=>m.every(Number.isFinite)))
    assert.ok(boxes.every(([k,d,x,y,w,h,l])=>k&&[d,x,y,w,h,l].every(Number.isFinite)&&w>0&&h>0&&l>0))
    assert.ok(sweeps.every(([,a,z])=>z>a&&a>=st.d-st.half&&z<=st.d+st.half))
    for(const name of ['near','far']){
      const names=faces.filter(([key])=>key===name)
      if(upper){
        assert.ok(names.length>=4)
        assert.ok(names.every(([, , ,h,w])=>h<3&&w>4))
      }else assert.equal(names.length,0)
    }
    assert.equal(faces.filter(([k])=>k==='exit').length,upper?4:8)
    const mounts=[]
    supports(st.d-st.half,st.d+st.half,d=>mounts.push(d))
    assert.deepEqual(boxes.filter(([k,,,,w,h])=>k==='steel'&&w>7&&h===.14).map(([,d])=>d),mounts)
    assert.ok(faces.some(([k])=>k==='pole'))
    if(upper){
      assert.equal(faces.filter(([k])=>k==='waiting').length,4)
      assert.ok(members.some(({key})=>key==='daiso'))
      assert.ok(sweeps.some(([key])=>key==='oksu-mosaic'))
    }else{
      assert.equal(boxes.filter(([, , , , , , ,color])=>color===0xa53a2b).length,2)
      assert.equal(faces.filter(([k])=>k==='office').length,2)
      assert.ok(faces.some(([k])=>k==='transfer'))
      assert.ok(boxes.some(([k])=>k==='oksu-web'))
    }
    assert.ok(c.line.train.wire<6.55)
  }
})

test('The shared walkway follows the OSM bend and keeps its landing above the catenary',()=>{
  for(const key of ['K3','Kc']){
    const {render,members}=scene(key,1)
    render()
    const slabs=members.filter(({key,m})=>key==='cement'&&Math.abs(m[13]-23.45)<.001)
    assert.equal(slabs.length,2)
    for(const [i,[x,z]] of [[3519.2,2778.9],[3594.4,2825.8]].entries()){
      const {m}=slabs[i]
      const s=i===0?-1:1
      assert.ok(Math.hypot(m[12]+s*m[8]/2-x,m[14]+s*m[10]/2-z)<.4)
      assert.ok(Math.hypot(m[12]-s*m[8]/2-3548,m[14]-s*m[10]/2-2766)<.4)
    }
  }
})

// Fixed pieces of seoul-streets.bin below the two platforms, the walkway,
// the bridge joint, and the southwest approach toward Hannam.
test('Oksu station and walkway supports clear the lanes below',()=>{
  const roads=[
    [3468,2731,3507,2723,14],
    [3578.3,2764.7,3553.1,2785.7,14],
    [3534.9,2799.6,3512.5,2821.6,14],
    [3448,2686,3455,2703,5],
    [3455,2703,3461,2719,5],
    [3468,2731,3461,2719,5],
    [3435,2738,3468,2731,7],
    [3307,3226,3326,3187,17],
    [3346,3147,3365,3107,17]
  ]
  for(const route of ['K3','Kc'])for(const dir of [1,-1]){
    const {render,members}=scene(route,dir)
    render()
    const piers=members.filter(p=>p.key==='column')
    assert.ok(piers.length>30)
    for(const {m} of piers){
      const x=m[12],z=m[14]
      for(const [a,b,c,d,width] of roads){
        const dx=c-a,dz=d-b
        const f=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
        const clearance=Math.hypot(x-a-f*dx,z-b-f*dz)-width/2
        const radius=Math.hypot(m[0],m[2],m[8],m[10])/2
        assert.ok(clearance>radius,route+' '+dir+' pier at '+x+','+z+' by '+a+','+b)
      }
    }
  }
})

test('Twin tracks in the other alignment replace the yard overlay but preserve adjoining rows',()=>{
  const k3=scene('K3',1).c,kc=scene('Kc',1).c
  // Midpoints on the same tracks on either side of each scenery joint.
  for(const [x,z] of [[3315.8,3218.25],[3320,3221.15],[4040.3,2448.5],[4043.35,2451.6]]){
    assert.ok(oksuMapped(k3,x,z))
    assert.ok(!oksuMapped(kc,x,z))
  }
  for(const [x,z] of [[3308,3234.15],[3312.1,3237],[4051.4,2438.35],[4055.8,2440.4]])
    assert.ok(!oksuMapped(k3,x,z))
  assert.ok(oksuMapped(kc,3428.4,2497.65))
  assert.ok(!oksuMapped(k3,3428.4,2497.65))
  assert.ok(oksuCut(kc,3428.4,2497.65,34)<26)
  assert.ok(oksuCut(k3,3403.2,3041.7,23.6)<16)
  assert.equal(oksuCut(k3,3403.2,3041.7,7.5),7.5)
  assert.equal(oksuCut(k3,3700,2400,57),57)
})

test('Scenery tracks retain 1435 mm clear gauge and a smooth pitch at both approaches',()=>{
  for(const route of ['K3','Kc']){
    const {render,members}=scene(route,1)
    render()
    const rails=members.filter(m=>m.key==='steel'&&m.color===0x847365)
    assert.ok(rails.length>60&&rails.length%4===0)
    for(let i=0;i<rails.length;i+=2){
      const a=rails[i].m,b=rails[i+1].m
      const centres=Math.hypot(a[12]-b[12],a[14]-b[14])
      const gauge=centres-Math.hypot(a[0],a[2])
      assert.ok(Math.abs(gauge-1.435)<1e-6)
      assert.ok(Math.abs(a[9])/Math.hypot(a[8],a[10])<.03)
    }
    const end=(i,sign)=>{
      const a=rails.at(i).m,b=rails.at(i+1).m
      return [0,1,2].map(k=>(a[12+k]+b[12+k]+sign*a[8+k])/2+(k===1?.0835:0))
    }
    if(route==='K3'){
      // Allow for the 115 mm rail overlap on each end of the mesh.
      for(const [i,s,x,y,z] of [[0,-1,3316,10.378,3229.1],[2,-1,3311.9,11.158,3226.2],
        [-4,1,4049.9,17.966,2445.5],[-2,1,4046.8,18.239,2442.5]]){
        const [u,h,v]=end(i,s)
        assert.ok(Math.hypot(u-x,h-y,v-z)<.12)
      }
    }else{
      const [x,y,z]=end(-4,1),[u,h,v]=end(-2,1)
      assert.ok(Math.hypot((x+u)/2-3535.37,(y+h)/2-27.8,(z+v)/2-2807.03)<.16)
    }
  }
})

test('Exterior stairs have uninterrupted flights and grounded lower landings',()=>{
  for(const ground of [11.68,13.2,15.54]){
    const {render,members,c}=scene('K3',1)
    vergeLand.set(c,{ground:()=>ground})
    try{render()}finally{vergeLand.delete(c)}
    let count=0,y=22.21,stairs=0
    for(const {m,color} of members){
      if(color===0x918f87){
        const top=m[13]+m[5]/2
        assert.ok(y-top>0&&y-top<.18)
        y=top
        count++
      }else if(color===0xafa99d&&count){
        const expected=stairs%2===1?13.36:ground+.14
        assert.ok(count>=36&&count%3===0)
        assert.ok(Math.abs(m[13]+m[5]/2-y)<1e-6)
        assert.ok(Math.abs(expected-y)<1e-6)
        assert.ok(m[13]-m[5]/2<9)
        y=22.21
        count=0
        stairs++
      }
    }
    assert.equal(stairs,4)
    const walks=members.filter(m=>m.color===0x99968e)
    assert.equal(walks.length,2)
    for(const [i,{m}] of walks.entries()){
      const [x,z,u,v,w]=i?[3468,2731,3507,2723,14]:[3468,2731,3461,2719,5]
      // Keep the full width of each landing outside the asphalt, and
      // close enough to meet the curb under Dongho-ro.
      for(const s of [-1,1]){
        const dx=m[12]+(m[8]+s*m[0])/2-x,dz=m[14]+(m[10]+s*m[2])/2-z
        const clearance=Math.abs(dx*(v-z)-dz*(u-x))/Math.hypot(v-z,u-x)-w/2
        assert.ok(clearance>=0&&clearance<1.5)
      }
    }
    for(const x of [3456,3488])for(const z of [2688,2720,2752])
      assert.ok(Math.abs(oksuCut(c,x,z,ground)-13.14)<1e-6)
  }
})

test('The western handrails clear the utility span beside exits 5 and 6',()=>{
  // seoul-power.bin, poles 81746–81747. Lower cables are offset 0.32 m,
  // the upper arm extends 1 m to the station side of the span.
  const {render,members}=scene('K3',1)
  render()
  const rails=members.filter(({key,color,m})=>key==='steel'&&color===0xe4e1d8
    &&m[12]>3440&&m[12]<3470&&m[14]>2675&&m[14]<2720&&m[13]<24)
  assert.ok(rails.length>=12)
  for(const {m} of rails)for(const s of [-.5,.5])for(const t of [-.5,.5]){
    const x=m[12]+s*m[0]+t*m[8],y=m[13]+s*m[1]+t*m[9],z=m[14]+s*m[2]+t*m[10]
    const distance=((x-3449.5)*36-(z-2680.8)*15)/39
    assert.ok(distance>(y>22?1.03:.36))
  }
})
