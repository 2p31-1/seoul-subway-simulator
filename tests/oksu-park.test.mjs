import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {scenery} from '../scripts/seoul/audit-sidetracks.mjs'
import {oksuAxis,oksuCycle,oksuGround,oksuKnots,oksuOffset,oksuPath,oksuRoadLevel,oksuWidth} from '../src/scene/oksu-bank.ts'
import {oksuPark,oksuPier,oksuRamps} from '../src/scene/oksu-park.ts'
import {hanShore,hanWater,setHanWater} from '../src/scene/riverside.ts'

const course=code=>({line:{code}})
const near=(a,b)=>assert.ok(Math.abs(a-b)<1e-6,a+' vs '+b)
const land={ground:()=>7.46,railPierClear:()=>true}
function recorder(code='Kc'){
  const quads=[],blocks=[]
  return {course:course(code),kit:{has:()=>false},quads,blocks,
    quad(...arg){quads.push(arg)},block(...arg){blocks.push(arg)},rod(){},add(){}}
}

test('The Oksu underpass, ferry landing and Yongbi trail stay on the Han north cycleway',()=>{
  const c=course('Kc')
  for(const [x,z] of [[3472,2989],[3579,2873],[4627,2225],...oksuCycle]){
    near(oksuOffset(x,z),0)
    assert.ok(oksuPath(x,z))
    assert.ok(oksuWidth(x-z)>12)
    near(oksuGround(c,x,z,18),7.5)
    near(oksuGround(c,x,z,5),5)
    near(oksuGround(course('K7'),x,z,18),18)
  }
  for(let n=1;n<oksuKnots.length;n++){
    const t=oksuKnots[n]
    assert.ok(t>oksuKnots[n-1])
    assert.ok(Number.isFinite(oksuAxis(t)))
  }
  near(oksuGround(c,3100,2400,46),46)
  near(oksuGround(c,3468,2680,22),13.2)
  near(oksuGround(course('K3'),3468,2680,22),22)
})

test('Dumo piers stand in the river, retaining the dry spit, gangway and north bank paths',()=>{
  const bytes=gunzipSync(readFileSync(new URL('../public/data/seoul-han-water.bin',import.meta.url)))
  setHanWater(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength))
  for(const [x,z] of [[2897,4027],[2959,3972],[3188,3606],[3273,3443],[3337,3321],[3519,3010]])
    assert.ok(hanWater(x,z),'water at '+[x,z])
  for(const [x,z] of [...oksuCycle,[3479,2989],[3064,3846]])
    assert.ok(!hanWater(x,z),'dry path at '+[x,z])
  for(let t=-1183;t<=3423;t+=4){
    const q=(oksuAxis(t)+oksuWidth(t))*Math.SQRT1_2
    assert.ok(Math.abs(hanShore(q+t/2,q-t/2))<3,'shore at '+t)
  }
})

test('Cycleway centre stripe has no duplicate or missing segments at 250 m tile edges',()=>{
  const b=recorder()
  for(let i=11;i<=20;i++)for(let j=6;j<=16;j++)oksuPark(b,land,i,j)
  const stripe=b.quads.filter(q=>q[5]===0xf0be51)
  const t=p=>p.x-p.z
  stripe.sort((a,c)=>t(a[1])-t(c[1]))
  assert.ok(stripe.length>400)
  near(t(stripe[0][1]),-1183)
  near(t(stripe.at(-1)[4]),3423)
  for(let n=1;n<stripe.length;n++){
    near(stripe[n][1].distanceTo(stripe[n-1][4]),0)
    near(stripe[n][2].distanceTo(stripe[n-1][3]),0)
  }
  for(const [,a,c,d,e] of b.quads){
    assert.ok(Number.isFinite(a.x+a.y+a.z+c.x+c.y+c.z+d.x+d.y+d.z+e.x+e.y+e.z))
  }
  const outside=recorder('K2')
  oksuPark(outside,land,14,11)
  assert.equal(outside.quads.length,0)
})

test('Dumo deck under Dongho Bridge is continuous above the Oksu plaza in both scenes',()=>{
  const roads=[[3481,3008,3461,3047],[3504,2970,3481,3008],[3545,2917,3524,2944],
    [3570,2932,3607,2902],[3598,2871,3571,2894],[3690,2794,3657,2821]]
  for(const code of ['Kc','K3']){
    const b=recorder(code)
    for(const [x,z,u,v] of roads){
      const row=[x,z,u,v,14,1,4,0,1]
      const a=oksuRoadLevel(b.course,row,x,z),c=oksuRoadLevel(b.course,row,u,v)
      assert.ok(a>15&&a<19)
      assert.ok(Math.abs(a-c)<.055*Math.hypot(u-x,v-z))
      assert.equal(oksuRoadLevel(course('K1'),row,x,z),undefined)
      assert.equal(oksuPier(b,row,a,c,land),true)
    }
    const piers=b.blocks.filter(p=>p[0]==='seoul-pier'&&p[5]>2)
    assert.equal(piers.length,roads.length)
    for(const [,x,y,z,,height] of piers){
      assert.ok(y-height/2<land.ground(x,z))
      assert.ok(Math.abs(oksuOffset(x,z))>=3)
    }
  }
  assert.equal(oksuRoadLevel(course('Kc'),[3548,2808,3564,2844,10,1,3,0,0],3548,2808),undefined)
})

test('In the Line 3 background the hillside road follows the Gyeongwon terrace and retains its bank',()=>{
  const b=recorder('K3')
  const r=[3210,3425,3229,3386,17,0,2,2,0,1250]
  const a=oksuRoadLevel(b.course,r,3210,3425),c=oksuRoadLevel(b.course,r,3229,3386)
  assert.ok(a>12&&a<17&&c>12&&c<17)
  assert.equal(oksuPier(b,r,a,c,land),true)
  assert.equal(b.blocks.length,0)
  assert.ok(b.quads.some(([mat,,,p])=>mat==='cement'&&p.y<land.ground(p.x,p.z)))
  assert.equal(oksuRoadLevel(course('Kc'),r,3210,3425),undefined)
  assert.equal(oksuRoadLevel(b.course,[...r.slice(0,9),5000],3210,3425),undefined)
  assert.equal(oksuRoadLevel(b.course,[...r.slice(0,5),1,...r.slice(6)],3210,3425),undefined)
})

test('Upper Seobinggo-ro meets Ttukseom-ro without sending its columns through the lower road',()=>{
  for(const code of ['Kc','K3']){
    const b=recorder(code)
    const upper=code==='Kc'?[3210.6,3400.3,3193.6,3436.3]:[3216,3403,3199,3439]
    const [x,z,u,v]=upper,row=[...upper,7,1,2,0,0,5232]
    const a=oksuRoadLevel(b.course,row,x,z),c=oksuRoadLevel(b.course,row,u,v)
    assert.ok(a>18&&a<22)
    assert.ok(Math.abs(a-c)<.055*Math.hypot(x-u,z-v))
    assert.equal(oksuPier(b,row,a,c,land),true)
    const [,px,y,pz,,h]=b.blocks.find(([mat])=>mat==='cement')
    assert.ok(y-h/2<land.ground(px,pz))
    assert.ok((px-(x+u)/2)*(z-v)+(pz-(z+v)/2)*(u-x)>6*Math.hypot(x-u,z-v))
    const [dx,dz]=code==='Kc'?[3351.352,3100.176]:[3363,3106]
    const link=[...row.slice(0,9),1077]
    near(oksuRoadLevel(b.course,row,dx,dz),oksuRoadLevel(b.course,link,dx,dz))
    if(code==='K3'){
      const lower=[3210,3425,3229,3386,17,0,2,2,0,1250]
      assert.ok(a-oksuRoadLevel(b.course,lower,3210,3425)>5.8)
    }
  }
})

test('The approach piers leave the Hannam and Eungbong cycleway connections open',()=>{
  for(const code of ['Kc','K3']){
    const b=recorder(code)
    assert.equal(oksuPier(b,[2845,4037,2810,4060,14,1,4,0,1,3765],18.3,18.3,land),true)
    const [,x,,z]=b.blocks.find(r=>r[4]===3.24)
    const distance=Math.abs((x-2826)*8+(z-4047)*15)/17
    assert.ok(distance>4.5)
  }
  const b=recorder('K3')
  assert.equal(oksuPier(b,[5109.5,1741.1,5098.7,1701,17,1,5,0,0,4642],19,19,land),true)
  const [,x,,z]=b.blocks[0]
  assert.ok(Math.abs((x-5123)*70+(z-1700)*79)/Math.hypot(70,79)>10)
})

test('The west path continues past Hannam Station underneath both carriageways',()=>{
  const b=recorder()
  for(let i=9;i<=11;i++)for(let j=16;j<=17;j++)oksuPark(b,land,i,j)
  const stripe=b.quads.filter(q=>q[5]===0xeebc51)
    .map(([,a,c,d,e])=>[a.clone().lerp(c,.5),d.clone().lerp(e,.5)])
    .sort(([a],[b])=>b.x-a.x)
  near(stripe[0][0].x,2850)
  near(stripe.at(-1)[1].x,2314)
  for(let i=1;i<stripe.length;i++)near(stripe[i-1][1].distanceTo(stripe[i][0]),0)
  for(const [x,z,u,v,chain] of [[2308,4444,2337,4418,1347],[2456,4318,2487,4294,1347],
    [2564,4219,2528,4242,3765],[2528,4242,2500,4261,3765]]){
    const pier=recorder()
    assert.equal(oksuPier(pier,[x,z,u,v,14,1,4,0,1,chain],21,21,land),true)
    const [,px,,pz]=pier.blocks.find(r=>r[4]===3.24)
    for(const [a,c] of stripe){
      const dx=c.x-a.x,dz=c.z-a.z
      const f=Math.max(0,Math.min(1,((px-a.x)*dx+(pz-a.z)*dz)/(dx*dx+dz*dz)))
      assert.ok(Math.hypot(px-a.x-dx*f,pz-a.z-dz*f)>4.5)
    }
  }
})

test('Both background Gyeongwon tracks remain exposed below the hillside from Line 3',()=>{
  for(const dir of [-1,1]){
    const scene=scenery('K3',dir)
    let checked=0
    for(let i=10;i<14;i++)for(let j=12;j<17;j++){
      for(const {x,z,u,v,y,h} of scene.backgroundTracks(i,j)){
        if(x-z>90||x-z< -1120||Math.abs(oksuOffset(x,z))>36)continue
        const dx=u-x,dz=v-z,len=Math.hypot(dx,dz)
        assert.ok(Math.abs(y-h)<.035*len,'grade near '+[x,z])
        for(let k=0;k<=40;k++)for(const r of [-.751,.751]){
          const f=k/40,a=x+dx*f+r*dz/len,d=z+dz*f-r*dx/len
          assert.ok(y+(h-y)*f+.48>scene.ground(a,d),'covered rail at '+[a,d])
        }
        checked++
      }
    }
    assert.ok(checked>70)
  }
})

test('Hannam and Yongbi links have no missing spans, vertical steps or piers blocking the lower turn',()=>{
  for(const code of ['Kc','K3']){
    const b=recorder(code)
    for(let i=11;i<=20;i++)for(let j=8;j<=16;j++)oksuRamps(b,land,i,j)
    for(const [x,z,u,v,w] of [
      [2830,4076,2863,4051,14],[3064,3846,3081,3815,14],
      [4530,2570,4564,2584,17],[4580,2572,4544,2556,10]
    ]){
      const row=[x,z,u,v,w,1,4,0,1]
      oksuPier(b,row,oksuRoadLevel(b.course,row,x,z),oksuRoadLevel(b.course,row,u,v),land)
    }
    const links=b.quads.filter(q=>q[5]===0x8199b4)
    const ends=new Map()
    const piers=b.blocks.filter(p=>p[0]==='seoul-pier'&&p[4]===3.24)
    assert.equal(piers.length,4)
    for(const [,p,q,r,s] of links){
      const a=p.clone().lerp(q,.5),c=s.clone().lerp(r,.5)
      const dx=c.x-a.x,dz=c.z-a.z
      assert.ok(Math.abs(c.y-a.y)<.055*Math.hypot(dx,dz))
      for(const e of [a,c]){
        const key=[Math.round(e.x),Math.round(e.z)].join(',')
        const prev=ends.get(key)
        if(prev)near(prev.y,e.y)
        ends.set(key,{y:e.y,n:(prev?.n??0)+1})
      }
      for(const [,x,y,z,,h] of piers){
        if(y+h/2<Math.min(a.y,c.y))continue
        const f=Math.min(1,Math.max(0,((x-a.x)*dx+(z-a.z)*dz)/(dx*dx+dz*dz)))
        assert.ok(Math.hypot(x-a.x-f*dx,z-a.z-f*dz)>4.5)
      }
    }
    const exposed=[...ends].filter(([,p])=>p.n===1).map(([k])=>k).sort()
    assert.deepEqual(exposed,['2989,4204','2834,4081','3012,4175','3066,3850','3968,2495','3991,2483',
      '4346,2477','4530,2577','4797,2341','4817,2313','4889,2718','5014,2817'].sort())
  }
})
