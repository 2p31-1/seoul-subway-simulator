import {Vector3 as V,Matrix4,PlaneGeometry,MeshStandardMaterial,RepeatWrapping,IcosahedronGeometry} from 'three'
import {mix,smoothstep} from '../lines.ts'
import {random,type Batch} from './geometry.ts'
import type {SeoulLand} from './seoul-land.ts'
import {tree} from './seoul-facades.ts'
import {oksuAxis,oksuKnots,oksuOffset,oksuRoadLevel,oksuStreetGrade,oksuWidth,ttukseomLinkLevel} from './oksu-bank.ts'
import {marking} from './street-finish.ts'
import {canvasMap} from './materials.ts'
import {bankSurface} from './rail-ground.ts'
import {bikeRack} from './park-bikes.ts'

type XY=[number,number]
type Section={t:number,edge:number,at:(q:number,y:number)=>V}
const level=8
const pier:XY[]=[[3472,2989],[3524,3023]] // OSM 1419166024
const cycleBridge:XY[]=[[4641,2240],[4738,2371]] // OSM 750018658
const underpass:XY[]=[[3555,2829],[3579,2873]] // OSM 884200162
const gate:XY[]=[[4086,2449],[4078,2436],[4062,2380]] // OSM 538878489
const hannamPath:XY[]=[
  [2850,4033],[2835,4042],[2826,4047],[2811,4055],[2799,4061],[2760,4080],[2741,4090],
  [2669,4131],[2642,4146],[2626,4154],[2613,4163],[2607,4168],[2591,4182],
  [2564,4207],[2550,4218],[2521,4248],[2492,4279],[2463,4316],[2454,4326],
  [2395,4381],[2383,4392],[2343,4421],[2329,4430],[2314,4437]
]
const eungbongPath:XY[]=[[5123,1700],[5136,1691],[5149,1682],[5195,1652],[5245,1619]]
const lowerTurns:XY[]=[[4519,2599],[4568,2557],[4600,2530],[4575,2561],[4534,2598]]
const walk:XY[]=[
  [4161,2410],[4215,2417],[4247,2399],[4269,2392],[4282,2376],[4312,2372],
  [4336,2366],[4349,2359],[4376,2329],[4406,2327],[4483,2285],[4519,2282],
  [4531,2275],[4551,2256],[4564,2253],[4599,2253],[4633,2237]
] // OSM 1506871341
const trail:XY[]=[
  [4190,2414],[4231,2387],[4261,2382],[4272,2373],[4304,2357],[4324,2352],
  [4344,2339],[4355,2338],[4367,2325],[4407,2317],[4446,2298],[4491,2275],
  [4527,2267],[4552,2251],[4560,2248],[4592,2249],[4617,2245]
] // OSM 1506871347
const cross=(t:number):Section=>{
  const s=oksuAxis(t)
  return {t,edge:oksuWidth(t),at:(q,y)=>new V(t*.5+(s+q)*Math.SQRT1_2,y,(s+q)*Math.SQRT1_2-t*.5)}
}
function near(line:XY[],x:number,z:number){
  let r=Infinity
  for(let i=1;i<line.length;i++){
    const [a,b]=line[i-1],[u,v]=line[i],dx=u-a,dz=v-b
    const w=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
    r=Math.min(r,(x-a-w*dx)**2+(z-b-w*dz)**2)
  }
  return Math.sqrt(r)
}

const wash=new PlaneGeometry()

function hillsideWall(b:Batch,row:number[],a:number,c:number,land:SeoulLand){
  const [x,z,u,v,w]=row,dx=u-x,dz=v-z,len=Math.hypot(dx,dz)
  const corner=(s:number,f:number)=>{
    const t=f+(f?1:-1)*.46/len
    return new V(x+t*dx+s*w*.455*dz/len,mix(a,c,t)-.54,z+t*dz-s*w*.455*dx/len)
  }
  for(const s of [1,-1]){
    const p=corner(s,0),q=corner(s,1)
    const foot=Math.min(land.ground(p.x,p.z),land.ground(q.x,q.z),land.ground((x+u)/2,(z+v)/2))-1.2
    if(foot>=Math.min(p.y,q.y))continue
    const r=q.clone().setY(foot),t=p.clone().setY(foot)
    b.quad('cement',p,q,r,t,0xa09c90,4.7)
    for(let i=0;i<len;i+=5.4){
      b.rod('base',p.clone().lerp(q,i/len),t.clone().lerp(r,i/len),.047,0x77736a,.061)
    }
    const e=corner(-s,0)
    b.quad('cement',p,t,e.clone().setY(foot),e,0x908b80,4.7)
  }
  return true
}

// The hillside side of the split road has room for the supports.
// Project a cantilever over the lower carriageway to carry the upper one.
function hillsideBridge(b:Batch,row:number[],a:number,c:number,land:SeoulLand){
  const [x,z,u,v,w]=row,dx=u-x,dz=v-z,len=Math.hypot(dx,dz)
  const at=(t:number,q:number,h:number)=>new V(x+dx*t-dz*q/len,mix(a,c,t)+h,z+dz*t+dx*q/len)
  for(const s of [-1,1]){
    const q=s*w*.4
    b.rod('base',at(0,q,-.87),at(1,q,-.87),.53,0x526f64,.28)
    b.rod('base',at(0,q,-1.14),at(1,q,-1.14),.09,0x779284,.54)
  }
  const offset=(dz>0?1:-1)*(x<3045?11.7:b.course.line.code==='K3'?9.75:6.75)
  const span=Math.abs(offset)+w*.45
  const p=at(.5,offset,-1.82),cap=at(.5,offset-Math.sign(offset)*span*.5,-1.49),yaw=Math.atan2(dx,dz)
  const foot=land.ground(p.x,p.z)-.8
  if(foot>=p.y)return true
  b.block('cement',p.x,(p.y+foot)*.5,p.z,1.55,p.y-foot,1.74,0xbcb7ad,yaw)
  b.block('base',cap.x,cap.y,cap.z,span+1.4,.8,1.8,0x617c6c,yaw)
  return true
}

// Pale green plate girders over the Yongbi bicycle junction. Both road
// directions share the profile generated for Ttukseom-ro. The two arms
// are encoded as chains 4876 and 7189 in the divided street layer.
function yongbiDeck(b:Batch,row:number[],a:number,c:number,land:SeoulLand){
  const [x,z,u,v,w]=row
  const dx=u-x,dz=v-z,l=Math.hypot(dx,dz)
  const at=(f:number,q:number,y:number)=>new V(x+f*dx+dz*q/l,mix(a,c,f)+y,z+f*dz-dx*q/l)
  const half=w*.45
  for(const s of [1,-1]){
    const f=s>0?0:1,r=1-f,t=s*half
    b.quad('base',at(f,t,-.65),at(r,t,-.65),at(r,t,-2.53),at(f,t,-2.53),0x8db394)
    b.rod('base',at(0,t,-2.47),at(1,t,-2.47),.074,0x4b7264,.23)
    for(let k=0;k<l;k+=5.2)b.rod('base',at(k/l,t,-.64),at(k/l,t,-2.52),.092,0x6e9183,.13)
  }
  b.quad('base',at(0,half,-2.42),at(1,half,-2.42),at(1,-half,-2.42),at(0,-half,-2.42),0x517062)
  if(l<16)return true
  // Leave the circular trail, bridge landing and paved rest area clear.
  const f=x>4622&&x<4624?.72:x>4643&&x<4645?.94:.5
  const p=at(f,0,-2.86),foot=land.ground(p.x,p.z)-.8
  if(p.y<=foot||near(cycleBridge,p.x,p.z)<4.5)return true
  b.block('cement',p.x,p.y,p.z,w*.96,1.13,2.65,0xd5ccc1,Math.atan2(dx,dz))
  const q=at(f,0,-3.22)
  b.rod('cement',q,new V(q.x,foot,q.z),1.41,0xc9c3af)
  if(foot<5.3)b.rod('cement',new V(q.x,5.3,q.z),new V(q.x,7.62,q.z),1.425,0xf5f3e9)
  return true
}

// Offset each column within its cap so the path and gangway remain open.
// The deck and moving traffic still use the shared OSM road profile.
export function oksuPier(b:Batch,row:number[],a:number,c:number,land:SeoulLand){
  const [x,z,u,v,w]=row
  if(x>=4622&&x<4820&&z>2200&&z<2310&&row[5]&&(row[9]===4876||row[9]===7189)&&
    (b.course.line.code==='K3'||b.course.line.code==='Kc'))return yongbiDeck(b,row,a,c,land)
  if(!row[8]){
    if((row[9]===5232||row[9]===1077)&&row[5]&&oksuRoadLevel(b.course,row,x,z)!==undefined)
      return hillsideBridge(b,row,a,c,land)
    if(b.course.line.code==='K3'&&row[9]===4642&&x>5109&&x<5110&&z>1741&&z<1742){
      // Leave the same free passage as the active Gyeongwon overpass.
      const px=mix(x,u,.18),pz=mix(z,v,.18),y=mix(a,c,.18),foot=land.ground(px,pz)
      if(y>foot+.79)b.block('cement',px,(y+foot-1)*.5,pz,w*.58,y-foot+.4,1.85,0xa29e95,Math.atan2(u-x,v-z))
      return true
    }
    if((row[9]===1250||row[9]===5232)&&oksuStreetGrade(b.course,row,x,z)!==undefined)
      return hillsideWall(b,row,a,c,land)
    return false
  }
  // West of Hannam Station the motorway keeps the shared grade. Carry
  // its box girders over the cycleway with the same offset supports.
  const west=x>=2308&&x<=2810&&z>4050&&z<4450&&row[5]&&w===14&&
    (row[9]===1347||row[9]===3765)&&(b.course.line.code==='Kc'||b.course.line.code==='K3')
  if(!west&&(oksuRoadLevel(b.course,row,x,z)===undefined||oksuRoadLevel(b.course,row,u,v)===undefined))return false
  const l=Math.hypot(u-x,v-z),dx=(u-x)/l,dz=(v-z)/l,angle=Math.atan2(dx,dz)
  const at=(f:number,q:number,y:number)=>new V(mix(x,u,f)-q*dz,mix(a,c,f)+y,mix(z,v,f)+q*dx)
  if(x===3064&&z===3846&&u===3081)hannamRamp(b,land,true,a)
  if(x===2830&&z===4076&&u===2863)hannamRamp(b,land,false,a)
  // Haunched concrete boxes, with the darker soffit between them. Lean
  // each end with the longitudinal grade instead of stepping from pier to pier.
  const ends=.5/l
  for(const sign of [-1,1]){
    const outer=sign*w*.46,inner=sign*w*.34
    const hi=(f:number)=>at(f,outer,-.68),lo=(f:number)=>at(f,inner,-2.17)
    const p=sign>0?1+ends:-ends,r=1-p
    b.quad('cement',hi(p),hi(r),lo(r),lo(p),0xd1c9bc,4)
  }
  const bottom=(f:number,q:number)=>at(f,q*w*.34,-2.17)
  b.quad('cement',bottom(-ends,-1),bottom(1+ends,-1),bottom(1+ends,1),bottom(-ends,1),0x8c8173,4)
  let best=-Infinity,span=.5,shift=0
  const choices=[0,-w*.19,w*.19,-w*.28,w*.28]
  if(x<2860)choices.push(-w*.36,w*.36)
  for(const f of [.5,.32,.68,.17,.83])for(const q of choices){
    const p=at(f,q,0),axis=oksuOffset(p.x,p.z)
    const trail=p.x-p.z< -1183?near(hannamPath,p.x,p.z)-4.6:Math.abs(axis-1.1)-5
    const clear=Math.min(trail,x<4480?Infinity:near(lowerTurns,p.x,p.z)-5.3,
      near(pier,p.x,p.z)-5.9,near(underpass,p.x,p.z)-5,near(gate,p.x,p.z)-4)
    const score=Math.min(clear,1)-Math.abs(f-.5)-Math.abs(q)*.05
    if(score>best){span=f;shift=q;best=score}
  }
  const p=at(span,shift,0),bearing=at(span,0,-2.55)
  const foot=land.ground(p.x,p.z)-.7,top=p.y-2.81
  if(foot>=top)return false
  const cap=Math.max(w*.65,Math.abs(shift)*2+3.7)
  b.block('seoul-pier',bearing.x,bearing.y,bearing.z,cap,.86,2.54,0xaea598,angle)
  b.block('seoul-pier',p.x,(top+foot)/2,p.z,3.24,top-foot,1.94,0xc5beb1,angle)
  // Dumo's short transverse haunches and the inspection recesses on
  // either side of each column are visible from the riverside bikeway.
  for(const sign of [-1,1]){
    const q=shift+sign*1.46,r=sign*(cap*.5-.22)
    const lo=span-.94/l,hi=span+.94/l
    for(const f of [lo,hi])b.quad('cement',at(f,q,-2.84),at(f,r,-2.84),
      at(f,q+.18*sign,-4.14),at(f,q,-4.14),0xc7c1b6,3)
    b.quad('cement',at(lo,r,-2.84),at(hi,r,-2.84),
      at(hi,q+.18*sign,-4.14),at(lo,q+.18*sign,-4.14),0xb3ab9f,3)
    if(foot<9){
      const slot=at(span,shift+sign*1.621,-5.26)
      b.block('base',slot.x,slot.y,slot.z,.041,.75,.49,0x4d4537,angle)
    }
  }
  if(foot<5.5)b.block('seoul-pier',p.x,5.77,p.z,3.31,.93,2.01,0x928778,angle)
  // Approximate the city's 2026 golden-sand lighting scheme on the 1 km
  // section by Oksu. Use the existing dusk, night and rain dimmer.
  if(x-z>15&&x-z<1390&&b.kit.has('Street LEDs')){
    const h=top-5.7
    for(const sign of [-1,1]){
      const y=-2.17,t=w*.34*sign
      b.rod('Street LEDs',at(0,t,y),at(1,t,y),.045,0xffce8b,.071)
      const face=at(span,shift+sign*1.65,-2.82-h*.38)
      const rot=new Matrix4().makeRotationY(angle-sign*Math.PI*.5)
      b.add(wash,'Street lighting',rot.scale(new V(2,h*.88,1)).setPosition(face),0xffbc6f)
    }
    if(oksuOffset(p.x,p.z)<oksuWidth(p.x-p.z)-9){
      const glow=at(span,shift,0)
      glow.y=Math.max(8.16,foot+.8)
      b.add(marking,'Street lighting',new Matrix4().makeScale(19,1,19).setPosition(glow),0xffbc70)
    }
  }
  return true
}

const inTile=(x:number,z:number,i:number,j:number)=>Math.floor(x/250)===i&&Math.floor(z/250)===j
const plaza=(t:number)=>smoothstep(302,420,t)*(1-smoothstep(732,843,t))
const sidewalk=(t:number)=>1.99+2.87*smoothstep(170,300,t)

// Speckled warm and cool setts seen by the landing. Sample in projected
// metres to keep the joints aligned across the curved path and tile seams.
function pavers(b:Batch){
  const key='Oksu paving'
  if(typeof document==='undefined')return 'granite'
  if(b.kit.has(key))return key
  const map=b.kit.keep(canvasMap(512,512,c=>{
    const rng=random(1419166)
    c.fillStyle='#78776e';c.fillRect(0,0,512,512)
    for(let i=0;i<16;i++)for(let j=0;j<16;j++){
      const light=rng()
      c.fillStyle=light<.09?'#74787f':light<.22?'#d5d1c8':light<.53?'#aeafaf':light<.7?'#b2a899':'#bbbbb9'
      c.fillRect(i*32+1,j*32+1,31,31)
    }
    const data=c.getImageData(0,0,512,512)
    for(let k=0;k<data.data.length;k+=4){
      const grain=(rng()+rng()-1)*31
      for(let n=0;n<3;n++)data.data[k+n]+=grain
    }
    c.putImageData(data,0,0)
  }))
  map.wrapS=map.wrapT=RepeatWrapping
  b.kit.set(key,new MeshStandardMaterial({map,roughness:.81}))
  b.kit.material(key,true).onBeforeCompile=s=>{
    s.vertexShader=s.vertexShader.replace('#include <uv_vertex>',
      '#include <uv_vertex>\n vMapUv = vec2(position.x + position.z, position.x - position.z) / 8.6;')
  }
  return key
}

const rock=new IcosahedronGeometry(1,1)
const blossom=new IcosahedronGeometry(1,0)
function sectionStrip(b:Batch,land:SeoulLand,a:Section,c:Section){
  const t=(a.t+c.t)*.5,west=t<1550,quay=plaza(t)>.5
  const rng=random(Math.round(t*884)),grass=bankSurface(b)
  const strip=(mat:string,color:number,y:number,q0:number,q1:number,tile=3)=>
    b.quad(mat,a.at(q0,y),a.at(q1,y),c.at(q1,y),c.at(q0,y),color,tile)

  // Sloped gravel facing and riprap reach into the Han, not a flat patch
  // of the satellite image. Keep the footpath on a continuous bench.
  const toe=(s:Section)=>s.at(s.edge+1.7,4.9)
  const lip=(s:Section)=>s.at(s.edge-4.5-4.5*smoothstep(1530,1610,s.t),level-.68)
  const brow=(s:Section)=>s.at(s.edge-7-7*smoothstep(1530,1610,s.t),level-.23)
  const path=(s:Section)=>s.at(sidewalk(s.t)+.34+plaza(s.t)*10,level-.06)
  const curb=(s:Section,y:number)=>s.at(sidewalk(s.t),y)
  const railway=(s:Section)=>{
    const p=s.at(-16,level)
    p.y=land.ground(p.x,p.z)-.17
    return p
  }
  b.quad('stone',lip(a),toe(a),toe(c),lip(c),0x99baf3,4.8)
  b.quad(grass,brow(a),lip(a),lip(c),brow(c),0xf4e7d1,14)
  b.quad(grass,path(a),brow(a),brow(c),path(c),0xeaf2df,21)
  b.quad(grass,railway(a),a.at(-4,7.95),c.at(-4,7.95),railway(c),0xecf6e3,17)
  const apron=quay?pavers(b):grass
  b.quad(apron,curb(a,7.98),path(a),path(c),curb(c,7.98),0xf9f8f0,17)
  strip(apron,0xf2f3ed,7.98,-4.08,-1.5,17)
  strip('bed',0x7488a3,7.99,-1.64,1.64,2.6)
  b.quad(quay?apron:'cement',a.at(1.64,7.99),curb(a,7.99),curb(c,7.99),c.at(1.64,7.99),
    quay?0xebe8df:0xe4d4bb,2.2)
  strip('base',0xf5ecd8,8.02,-1.53,-1.44)
  strip('base',0xf5ecd8,8.02,1.44,1.53)
  strip('base',0xf0be51,8.02,-.045,.045)
  if(Math.floor(a.t/243)!==Math.floor(c.t/243)&&c.t-a.t>5){
    for(const s of [1,-1]){
      const at=(f:number,q:number)=>cross(t+s*f).at(s*(.77+q),8.031)
      b.quad('base',at(-1.45,-.066),at(-1.45,.066),at(.39,.066),at(.39,-.066),0xeee9de)
      b.quad('base',at(.1,-.36),at(.1,.36),at(1.5,.02),at(1.5,-.02),0xeee9de)
    }
  }
  // Avoid bright point lights at noon. Light strips are visible at night.
  const p=a.at(-3.12,level),angle=Math.atan2(c.at(0,0).x-a.at(0,0).x,c.at(0,0).z-a.at(0,0).z)
  if(Math.floor(a.t/46)!==Math.floor(c.t/46)&&near(pier,p.x,p.z)>7&&near(underpass,p.x,p.z)>8){
    b.block('base',p.x,10.04,p.z,.137,4.23,.137,0x485053)
    b.block('base',p.x+.38,12.19,p.z+.38,1.28,.14,.33,0x464d50,-Math.PI/4)
    b.block(b.kit.has('Street LEDs')?'Street LEDs':'light',p.x+.65,12.094,p.z+.65,.57,.046,.26,0xf0ebcf,-Math.PI/4)
    if(b.kit.has('Street lighting')){
      const centre=a.at(0,8.12)
      b.add(marking,'Street lighting',new Matrix4().makeScale(12,1,12).setPosition(centre),0xffe7cb)
    }
  }
  const narrow=t<215
  if(quay||narrow){
    const barrier=(s:Section,y:number)=>s.at(sidewalk(s.t)+.27+plaza(s.t)*10,y)
    const u=barrier(a,8.44)
    if(near(pier,u.x,u.z)>8){
      const color=narrow?0x999e9e:0x46555a
      for(const y of [8.34,8.66,8.94])b.rod('base',barrier(a,y),barrier(c,y),.035,color)
      const v=barrier(c,8.44),count=Math.ceil(u.distanceTo(v)/3.35)
      for(let k=0;k<count;k++){
        const p=u.clone().lerp(v,k/count)
        b.block('base',p.x,p.y,p.z,.097,1.08,.097,color,angle)
      }
    }
  }
  // The natural strip widens towards Geumho. Mix low riverside growth
  // with a second row of taller trees between the walking paths.
  for(const q of [-8-rng()*3,a.edge-6-rng()*2,a.edge*.61]){
    const {x,z}=a.at(q,0)
    const high=!west&&q>10&&q<a.edge-15||q<0&&t>850
    if(quay&&q>0&&q<19||west&&q>0&&q<a.edge-9)continue
    if(t>1510&&Math.min(near(walk,x,z),near(trail,x,z),near(gate,x,z))<3.5)continue
    if(rng()<.36||near(pier,x,z)<6||near(underpass,x,z)<5)continue
    const h=high?4.9+rng()*5.6:1.02+rng()*1.97
    if(high&&!land.railPierClear(x,z,2.3))continue
    const y=q<0?Math.max(land.ground(x,z),7.45):q>a.edge-9?7.14:7.64
    tree(b,x,y,z,h,rng,h*(.68+rng()*.47)+.97,!high)
  }
  if(!quay&&t<1520){
    const r=a.at(a.edge-7.4,7.57)
    if(rng()>.28&&near(pier,r.x,r.z)>5)reeds(b,r.x,r.y,r.z,rng,false)
    if(narrow){
      const p=a.at(4.6+rng()*.83,7.6)
      tree(b,p.x,p.y,p.z,1+rng()*1.12,rng,2.1+rng()*1.45,true)
      // Irregular revetment stones and vines along the foot of the
      // railway embankment, behind the row of path lights.
      const n=Math.ceil(a.at(0,0).distanceTo(c.at(0,0))/1.12)
      for(let k=0;k<n;k++){
        const stone=cross(mix(a.t,c.t,k/n)).at(-4.33-rng()*.54,7.96)
        const m=new Matrix4().makeRotationY(1.1+rng()*.91)
        m.scale(new V(.75+rng()*.62,.53+rng()*.51,.55+rng()*.46)).setPosition(stone)
        b.add(rock,'cement',m,rng()<.5?0xacadaa:0xc0bbb0)
      }
      if(rng()>.21){
        const vine=a.at(-5.16,8.06)
        tree(b,vine.x,vine.y,vine.z,1.8+rng()*.93,rng,3.3+rng()*1.2,true)
      }
    }
  }
  if(!west){
    // Reed clumps along the water, with small patches of colour on the
    // landscaped side. Leave the pale walking and red-clay paths open.
    const {x,z}=a.at(a.edge-12,0)
    reeds(b,x,7.49,z,rng,false)
    const q=a.at(7.5+rng()*3,7.9)
    if(t>1710&&Math.min(near(walk,q.x,q.z),near(trail,q.x,q.z))>3.25)
      reeds(b,q.x,q.y,q.z,rng,t>2450)
    if(t>1725&&t<2330)geumhoGarden(b,land,a,rng)
  }
}

// The Geumho garden has two meandering paths. Keep an open view along
// the river and cluster the spring beds against the inland trail instead.
function geumhoGarden(b:Batch,land:SeoulLand,s:Section,rng:()=>number){
  for(let q=13+rng()*7;q<s.edge-14;q+=9+rng()*5){
    const {x,z}=s.at(q,0)
    const d=Math.min(near(walk,x,z),near(trail,x,z))
    if(d<3.7||near(gate,x,z)<4.5)continue
    if(d<9.5){
      reeds(b,x,7.94,z,rng,true)
      if(rng()<.47)tree(b,x,8,z,1.1+rng()*.58,rng,2.2+rng()*1.65,true)
    }else if(rng()<.38&&land.railPierClear(x,z,3)){
      const h=3.1+rng()*5.8
      tree(b,x,7.92,z,h,rng,h*.92)
    }
  }
}

function reeds(b:Batch,x:number,y:number,z:number,rng:()=>number,flowers:boolean){
  const bloom=flowers?[0xf2cb66,0xda7984,0xf3e4cd,0xd65a67,0xe88545][Math.floor(rng()*5)]:0
  for(let n=0;n<4;n++){
    const u=x+rng()*2.9-1.45,v=z+rng()*2.7-1.35
    const h=flowers?.37+rng()*.17:.47+rng()*.61
    const color=flowers?0x769642:rng()<.57?0x929358:0x797c4b
    for(let m=0;m<5;m++){
      const a=m*1.257+rng()*.52,dx=Math.cos(a),dz=Math.sin(a)
      const tip=new V(u+dx*h*.47,y+h*(.68+rng()*.39),v+dz*h*.47)
      b.quad('base',new V(u-dz*.086,y-.17,v+dx*.086),new V(u+dz*.086,y-.17,v-dx*.086),
        tip.clone().add(new V(dz*.023,0,-dx*.023)),tip,color)
      if(flowers&&m%2===0){
        const flower=new Matrix4().makeRotationY(a).scale(new V(.072,.103,.065)).setPosition(tip)
        b.add(blossom,'base',flower,bloom)
      }
    }
  }
}

// Route a continuous ribbon through mitred joints. The shape is shared
// by both sides of the station, independent of the player's train and yaw.
function ribbon(points:XY[],height:(t:number)=>number){
  let total=0
  const headings:number[]=[],lengths:number[]=[0]
  for(let n=1;n<points.length;n++){
    const [x,z]=points[n-1],[u,v]=points[n]
    total+=Math.hypot(u-x,v-z)
    headings.push(Math.atan2(u-x,v-z))
    lengths.push(total)
  }
  return points.map(([x,z],n)=>{
    const a=headings[Math.max(n-1,0)],b=headings[Math.min(n,headings.length-1)]
    const dx=Math.cos(a)+Math.cos(b),dz=-Math.sin(a)-Math.sin(b)
    const scale=1/Math.max(.84,1+Math.cos(b-a))
    const h=height(lengths[n]/total)
    return {x,z,h,at:(q:number,y=0)=>new V(x+dx*scale*q,h+y,z+dz*scale*q)}
  })
}

// OSM 919400907, 925101287 and 729984712. Follow the upper terrace to
// Hannam underpass and the path beyond Eungbong Bridge.
function tieIn(b:Batch,land:SeoulLand,west:boolean,i:number,j:number){
  const points=west?hannamPath:eungbongPath
  const first=cross(west?-1183:3423)
  const dense:XY[]=[points[0]]
  for(let n=1;n<points.length;n++){
    const [x,z]=points[n-1],[u,v]=points[n]
    const count=Math.ceil(Math.hypot(u-x,v-z)/5.5)
    for(let k=1;k<=count;k++)dense.push([mix(x,u,k/count),mix(z,v,k/count)])
  }
  const nodes=ribbon(dense,()=>7.99)
  const at=(i:number,q:number)=>{
    if(!i)return first.at(q,7.99)
    const v=nodes[i].at(west?q:-q)
    v.y=land.ground(v.x,v.z)+.105
    return v
  }
  const ends=[-4,west?2.33:5.2]
  for(let n=1;n<nodes.length;n++){
    const p=nodes[n-1],q=nodes[n]
    if(!inTile(.5*(p.x+q.x),.5*(p.z+q.z),i,j))continue
    for(const [lo,hi,mat,tint,h] of [
      [ends[0],-1.64,bankSurface(b),0xeaf2df,0],
      [-1.64,1.64,'bed',0x7488a3,0],
      [1.64,ends[1],'cement',0xe4d4bb,0],
      [-1.53,-1.44,'base',0xf5ecd8,.027],
      [1.44,1.53,'base',0xf5ecd8,.027],
      [-.045,.045,'base',0xeebc51,.027]
    ] as const){
      const corners=[at(n-1,lo),at(n-1,hi),at(n,hi),at(n,lo)]
      for(const v of corners)v.y+=h
      b.quad(mat,corners[0],corners[1],corners[2],corners[3],tint,2.6)
    }
    // Continue the low path lamps below the highway. The banks narrow
    // towards the underpass, so place shrubs only on open shoulders.
    if(n%8===4){
      const s=at(n,-2.85),e=at(n,-1.84)
      b.block('base',s.x,s.y+1.78,s.z,.13,3.69,.13,0x485053)
      const head=s.clone().lerp(e,.5)
      const yaw=Math.atan2(s.z-e.z,e.x-s.x)
      b.block('base',head.x,s.y+3.58,head.z,1.21,.16,.28,0x464d50,yaw)
      b.block(b.kit.has('Street LEDs')?'Street LEDs':'light',head.x,s.y+3.48,head.z,.68,.055,.22,0xf0ebcf,yaw)
      if(b.kit.has('Street lighting')){
        const center=at(n,0)
        b.add(marking,'Street lighting',new Matrix4().makeScale(10,1,10).setPosition(center.x,center.y+.12,center.z),0xffe7cb)
      }
    }
    if(west&&n%3===1){
      const rng=random(925101287+n)
      const q=at(n,4.8+rng()*1.3)
      if(land.railPierClear(q.x,q.z,1.9))
        tree(b,q.x,q.y-.12,q.z,1.4+rng(),rng,2.8+rng(),true)
    }
  }
  if(!inTile(points[0][0],points[0][1],i,j))return
  for(const q of ends){
    const a=at(0,q),c=at(1,q)
    b.quad('cement',a,c,c.clone().setY(c.y-.1),a.clone().setY(land.ground(a.x,a.z)-.17),0xb9b3a7,3)
  }
}

// OSM 183272715 + 1029225681 and 1029225682. The one-lane links were
// excluded from the streets layer. Join at the outside lane edges and
// carry the deck down to the Dumo level in one continuous grade.
function hannamRamp(b:Batch,land:SeoulLand,north:boolean,road:number){
  const points:XY[]=north?[
    [3012,4175],[2989,4136],[2963,4088],[2952,4065],[2947,4042],[2950,4022],
    [2963,3999],[2989,3967],[3019,3927],[3048,3881],[3066,3850]
  ]:[
    [2989,4204],[2956,4164],[2927,4133],[2908,4112],[2890,4100],[2878,4094],[2861,4091],[2849,4091],[2834,4081]
  ]
  const [x,z]=points[0]
  const top=30.4-7.4*((x-2835)*582+(z-3963)*787)/(582**2+787**2)
  ramp(b,land,ribbon(points,t=>mix(top,road,t)))
}

// Single-lane links omitted by the road width cutoff. Fit the short
// loop to the divided road edges, keeping the lower cycle deck clear.
// OSM 59079272, 59059292 and 59059279.
export function oksuRamps(b:Batch,land:SeoulLand,i:number,j:number){
  if(!['Kc','K3'].includes(b.course.line.code))return
  if(i===15&&j===9){
    // OSM 83339292 bridges the gap where the two carriageways divide.
    const points:XY[]=[[3968,2495],[3979,2489],[3990.6,2482.5]]
    const a=ttukseomLinkLevel(b.course,3968),c=ttukseomLinkLevel(b.course,3990.6)
    ramp(b,land,ribbon(points,f=>mix(a,c,f)))
  }
  if(i<17||i>20||j<9||j>11)return
  const loop:XY[]=[
    [4797,2341],[4774,2356],[4761,2365],[4750,2373],[4738,2381],[4727,2385],
    [4719,2387],[4712,2387],[4705,2387],[4699,2385],[4693,2382],[4683,2376],
    [4675,2366],[4669,2356],[4667,2344],[4667,2332],[4670,2321],[4677,2310],
    [4687,2301],[4699,2294],[4714,2289],[4730,2287],[4745,2288],[4762,2292],
    [4772,2295],[4795,2304],[4817,2313]
  ]
  const link:XY[]=[
    [4778,2366],[4762,2375],[4740,2394],[4723,2410],[4693,2438],[4673,2456],
    [4652,2475],[4632,2491],[4609,2509],[4601,2514],[4588,2520],[4574,2524],
    [4561,2527],[4546,2527],[4534,2527],[4520,2524],[4496,2517],[4455,2505],
    [4420,2494],[4383,2484],[4346,2477]
  ]
  const tile=(x:number,z:number)=>inTile(x,z,i,j)
  ramp(b,land,ribbon(loop,t=>mix(12.34,16.13,t)+1.27*Math.sin(t*Math.PI)),tile,true)
  ramp(b,land,ribbon(link,t=>mix(12.01,18.95,smoothstep(0,.86,t))),tile)
  // Both arms of Dongbu arterial (OSM 59059278 and 59059264) form
  // nested loops beneath the doubled highway. 769547608 is the direct
  // turn from the east. All three grades are visual estimates.
  const inner:XY[]=[
    [4530,2577],[4557,2598],[4581,2611],[4592,2620],[4604,2635],[4609,2652],
    [4608,2670],[4601,2684],[4586,2695],[4568,2700],[4556,2700],[4544,2696],
    [4533,2687],[4522,2673],[4516,2653],[4515,2639],[4518,2621],[4524,2609],
    [4534,2598],[4552,2581],[4575,2561],[4604,2537],[4638,2509],[4674,2480],
    [4708,2449],[4732,2433]
  ]
  const outer:XY[]=[
    [4778,2366],[4768,2381],[4737,2411],[4703,2443],[4654,2485],[4611,2521],
    [4568,2557],[4530,2589],[4519,2599],[4509,2618],[4505,2639],[4507,2661],
    [4516,2682],[4525,2694],[4537,2702],[4551,2708],[4564,2709],[4578,2707],
    [4609,2697],[4630,2690],[4646,2686],[4674,2685],[4703,2690],[4729,2701],
    [4768,2722],[4810,2745],[4852,2760],[4896,2775],[4931,2787],[4994,2814],[5014,2817]
  ]
  const turn:XY[]=[
    [4889,2718],[4848,2683],[4812,2663],[4776,2645],[4727,2622],[4693,2604],
    [4683,2598],[4668,2580],[4662,2569],[4656,2543],[4657,2530],[4664,2507],
    [4679,2486],[4714,2454],[4732,2433]
  ]
  ramp(b,land,ribbon(inner,t=>mix(18.95,11.88,smoothstep(0,.53,t))),tile)
  ramp(b,land,ribbon(outer,t=>mix(12.01,18.38,smoothstep(.46,.78,t))),tile)
  ramp(b,land,ribbon(turn,t=>mix(20.78,11.88,smoothstep(.28,.88,t))),tile)
}

function ramp(b:Batch,land:SeoulLand,nodes:ReturnType<typeof ribbon>,tile?:(x:number,z:number)=>boolean,green=false){
  let distance=0
  for(let k=1;k<nodes.length;k++){
    const p=nodes[k-1],q=nodes[k],w=2.54
    distance+=Math.hypot(q.x-p.x,q.z-p.z)
    const support=distance>=26&&k<nodes.length-1&&(!green||near(cycleBridge,q.x,q.z)>5.2)
    if(support)distance=0
    if(tile&&!tile((p.x+q.x)/2,(p.z+q.z)/2))continue
    b.quad('bed',p.at(w),p.at(-w),q.at(-w),q.at(w),0x8199b4,3)
    b.quad('cement',p.at(-w,-1.51),p.at(w,-1.51),q.at(w,-1.51),q.at(-w,-1.51),green?0x4b766a:0x6b7877,2.8)
    for(const s of [-1,1]){
      const a=s>0?p:q,c=s>0?q:p
      const parapet=k>1&&k<nodes.length-1?.62:0
      b.quad('cement',a.at(w*s,parapet),c.at(w*s,parapet),c.at(w*s,-.4),a.at(w*s,-.4),0xd1d1ca,3)
      b.quad('base',a.at(w*s,-.4),c.at(w*s,-.4),c.at(w*s,-1.51),a.at(w*s,-1.51),green?0x609381:0xb2aea4)
      if(green)b.rod('base',a.at(w*s,-.38),a.at(w*s,-1.51),.075,0x498373,.13)
      if(parapet)b.rod('base',p.at(w*s,.66),q.at(w*s,.66),.057,0x99a09c,.19)
      b.rod('base',p.at(1.98*s,.032),q.at(1.98*s,.032),.025,0xefe9da,.12)
    }
    if(!support)continue
    const foot=land.ground(q.x,q.z)-.6
    const y=q.h-1.46
    if(y<=foot+.1)continue
    if(green){
      b.rod('cement',q.at(0,-1.46),new V(q.x,foot,q.z),1.1,0xd2ccbb)
      if(foot<5.3)b.rod('cement',new V(q.x,5.3,q.z),new V(q.x,7.52,q.z),1.11,0xf8f8ea)
    }else b.block('seoul-pier',q.x,(y+foot)/2,q.z,2.38,y-foot,1.68,0xb4aea3,Math.atan2(q.x-p.x,q.z-p.z))
  }
}
function walkways(b:Batch,i:number,j:number){
  // The Geumho opening leads to a loop of dirt paths upstream from
  // Dumo. The sidewalk over Jungnangcheon is separate from the road.
  const path=(line:XY[],width:number,color:number,y:number,bridge=false,paving='bed')=>{
    const nodes=ribbon(line,t=>y+(bridge?Math.sin(t*Math.PI)*1.1:0))
    for(let n=1;n<nodes.length;n++){
      const a=nodes[n-1],c=nodes[n]
      if(!inTile((a.x+c.x)/2,(a.z+c.z)/2,i,j))continue
      const w=width/2
      const deck=bridge&&width===5.3
      const lane=(lo:number,hi:number,h:number,tint:number,mat='base')=>
        b.quad(mat,a.at(hi,h),a.at(lo,h),c.at(lo,h),c.at(hi,h),tint,2.5)
      if(deck){
        // The footway is on the downstream side when crossing south.
        lane(-w,-.76,0,0xead5bd,'cement')
        lane(-.76,w,0,0x747880,'bed')
        lane(-.93,-.85,.021,0xf7f4e8)
        lane(-.69,-.61,.021,0xf7f4e8)
        lane(.85,.94,.021,0xf6bc46)
        lane(2.45,2.54,.021,0xf7f4e8)
        b.quad('cement',a.at(-w,-.6),a.at(w,-.6),c.at(w,-.6),c.at(-w,-.6),0xb2aa9b)
      }else lane(-w,w,0,color,paving==='quay'?pavers(b):paving)
      if(!bridge)continue
      for(const s of [w,-w]){
        const u=s>0?a:c,v=s>0?c:a
        b.quad('cement',u.at(s),v.at(s),v.at(s,-.6),u.at(s,-.6),0xb3ab9e,3)
        b.rod('base',a.at(s,1.12),c.at(s,1.12),.061,deck?0x9f6e50:0x657174)
        for(const h of [.16,.94])b.rod('base',a.at(s,h),c.at(s,h),.04,0x465257)
        for(let r=0,count=Math.ceil(Math.hypot(a.x-c.x,a.z-c.z)/(deck?.58:2.9));r<count;r++){
          const p=a.at(s).lerp(c.at(s),r/count)
          const size=deck&&r%4!==0?.031:.085
          b.block('base',p.x,p.y+.54,p.z,size,1.13,size,0x465257)
        }
      }
      if(n>1)b.block('cement',a.x,(a.h+3.6)/2,a.z,1.5,a.h-4.5,1.55,0xb8ada0)
    }
  }
  path(walk,2.75,0xe1d2c3,8.01)
  path(trail,2.33,0xba855a,8.018)
  path([[4102,2469],[4121,2467],[4144,2438],[4166,2423],[4185,2421],[4190,2414]],2,0xc8a784,8.032)
  path([[4150,2463],[4165,2457],[4192,2437],[4198,2415]],2,0xc8a784,8.024)
  path([[4566,2240],[4603,2231],[4609,2232],[4610,2238],[4585,2245],[4567,2244],[4566,2240]],2.3,0xcd8750,8.04)
  path([[3555,2829],[3579,2873]],3.2,0xeae9df,8.03,false,'quay')
  path([[3472,2989],[3485.5,2997.9]],4.8,0xfafaf5,8.05,false,'quay')
  path([[4086,2449],[4078,2436],[4062,2380]],3,0x948474,8.03,true)
  path([[4086,2449],[4102,2469]],3,0x948474,8.03)
  // OSM 851205267, circular trail junction beneath Yongbi Bridge.
  const loop:XY[]=Array.from({length:21},(_,i)=>[4635.5+9*Math.cos(i*Math.PI/10),2223+9*Math.sin(i*Math.PI/10)])
  path(loop,3.1,0x928373,8.024)
  path([[4638,2232],[4641,2240]],4.6,0x998573,8.04)
  const spans:XY[]=Array.from({length:7},(_,k)=>[
    mix(cycleBridge[0][0],cycleBridge[1][0],k/6),mix(cycleBridge[0][1],cycleBridge[1][1],k/6)])
  path(spans,5.3,0xa89f8f,8.05,true)
  path([[4738,2371],[4757,2394],[4784,2436]],4.8,0x96836a,8.04)
}

function pierGuide(b:Batch){
  // Small sign on the dry side of the floating bridge.
  const x=3479,z=2989.6,key='Oksu pier guide'
  const yaw=Math.atan2(-52,-34)
  b.block('base',x,9.37,z,.98,2.79,.18,0x164267,yaw)
  if(typeof document==='undefined')return
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(256,512,(ctx,w,h)=>{
    ctx.fillStyle='#0c385c';ctx.fillRect(0,0,w,h)
    ctx.fillStyle='#52d0cf';ctx.fillRect(0,0,w,15)
    ctx.fillStyle='#fff';ctx.textAlign='center'
    ctx.font='bold 41px sans-serif';ctx.fillText('한강버스',w/2,77)
    ctx.font='bold 37px sans-serif';ctx.fillText('옥수선착장',w/2,136)
    ctx.font='24px sans-serif';ctx.fillText('Oksu Pier',w/2,177)
    ctx.fillRect(93,242,70,30);ctx.fillRect(111,231,34,11)
    ctx.beginPath();ctx.moveTo(61,278);ctx.lineTo(194,278);ctx.lineTo(163,318)
    ctx.lineTo(92,318);ctx.fill()
    ctx.fillRect(55,327,146,5)
    ctx.font='bold 98px sans-serif';ctx.fillText('↑',w/2,459)
  }))
  b.ownSign(key)
  const m=new Matrix4().makeRotationY(yaw).scale(new V(.94,1.88,1))
  b.add(wash,key,m.setPosition(x+.098*Math.sin(yaw),9.78,z+.098*Math.cos(yaw)),0xffffff)
  // Approximate wayfinding face for passengers leaving the ferry.
  const back='Oksu station transfer'
  if(!b.kit.has(back))b.kit.sign(back,canvasMap(256,512,(ctx,w,h)=>{
    ctx.fillStyle='#0c385c';ctx.fillRect(0,0,w,h)
    ctx.fillStyle='#52d0cf';ctx.fillRect(0,0,w,15)
    ctx.fillStyle='#fff';ctx.textAlign='center'
    ctx.font='bold 51px sans-serif';ctx.fillText('옥수역',w/2,106)
    ctx.font='26px sans-serif';ctx.fillText('Oksu Station',w/2,152)
    ctx.fillStyle='#ec6d1f';ctx.beginPath();ctx.arc(60,245,37,0,Math.PI*2);ctx.fill()
    ctx.fillStyle='#70c2a9';ctx.fillRect(107,209,128,72)
    ctx.fillStyle='#fff';ctx.font='bold 44px sans-serif';ctx.fillText('3',60,261)
    ctx.fillStyle='#132e3b';ctx.font='bold 23px sans-serif';ctx.fillText('경의중앙',171,254)
    ctx.fillStyle='#fff';ctx.font='bold 122px sans-serif';ctx.fillText('→',w/2,446)
  }))
  b.ownSign(back)
  const face=new Matrix4().makeRotationY(yaw+Math.PI).scale(new V(.94,1.88,1))
  b.add(wash,back,face.setPosition(x-.098*Math.sin(yaw),9.78,z-.098*Math.cos(yaw)),0xffffff)
}

// Distances on the Oksu riverside waypost in the June 2026 cycling
// photos (ipbg1.tistory.com/6882402). Face each arrow along the route.
function trailGuide(b:Batch){
  const p=cross(696).at(5.76,7.96),yaw=.56
  b.rod('base',p.clone(),p.clone().add(new V(0,3.39,0)),.075,0x30363d)
  b.rod('base',p.clone().add(new V(0,.55,0)),p.clone().add(new V(0,.63,0)),.082,0xd6b55d)
  if(typeof document==='undefined')return
  const rows=['군자교 6.5㎞','보광지하보도 3.3㎞','살곶이체육공원 3.6㎞','한남대교 1.3㎞','서울숲 2.3㎞']
  for(const s of [-1,1]){
    const key='Oksu trails '+s
    if(!b.kit.has(key)){
      b.kit.sign(key,canvasMap(640,480,c=>{
        c.fillStyle='#edeae2'
        for(const [x,r] of [[284,24],[319,38],[354,24]]){
          c.beginPath();c.arc(x,42,r,Math.PI,2*Math.PI);c.fill()
        }
        c.fillRect(260,42,118,9)
        rows.forEach((label,i)=>{
          const y=69+81*i,d=i%2===0?s:-s
          c.fillStyle='#145c98';c.strokeStyle='#273a4a';c.lineWidth=4
          c.beginPath();c.moveTo(320,y);c.lineTo(320+264*d,y);c.lineTo(320+295*d,y+31)
          c.lineTo(320+264*d,y+62);c.lineTo(320,y+62);c.closePath();c.fill();c.stroke()
          c.fillStyle='#f8faf8';c.font='500 34px Seoul,sans-serif';c.textAlign='center'
          c.fillText(label,320+143*d,y+44,233)
        })
      }),.72)
      b.kit.material(key).alphaTest=.48
    }
    b.ownSign(key)
    const face=new Matrix4().makeRotationY(s>0?yaw:yaw+Math.PI).scale(new V(2.16,1.62,1))
    b.add(wash,key,face.setPosition(p.x+s*.082*Math.sin(yaw),10.64,p.z+s*.082*Math.cos(yaw)),0xffffff)
  }
}

// OSM 729373006 and benches 7876362057–61 at Yongbi Rest Area.
function yongbi(b:Batch){
  b.quad('granite',new V(4645,8.01,2213),new V(4643,8.01,2228),
    new V(4663,8.01,2241),new V(4684,8.01,2230),0xc1b29d,2.3)
  for(const [x,z] of [[4677,2232],[4674,2234],[4670,2236],[4667,2237],[4664,2239]]){
    b.block('base',x,8.5,z,1.95,.15,.59,0x937158,.47)
    b.block('base',x-.16,8.77,z,1.95,.41,.095,0xa28166,.47)
    for(const s of [-1,1])b.block('base',x+s*.71,8.22,z-s*.36,.081,.47,.54,0x3a4445,.47)
  }
}
// Benches, open steel shelters and green rental bicycles at Oksu.
// Object dimensions and exact intervals are estimates from park photos.
function furniture(b:Batch,t:number,shade:boolean,bikes:boolean){
  const p=cross(t).at(9.4,7.95)
  const d=cross(t+1).at(9.4,0).sub(p),yaw=Math.atan2(d.x,d.z)
  if(bikes)return bikeRack(b,p,yaw+Math.PI)
  const u=Math.sin(yaw),v=Math.cos(yaw)
  const at=(w:number,h:number,l:number)=>new V(p.x-v*w+u*l,p.y+h,p.z+u*w+v*l)
  const box=(w:number,h:number,l:number,width:number,height:number,length:number,color:number)=>{
    const q=at(w,h,l)
    b.block('base',q.x,q.y,q.z,width,height,length,color,yaw)
  }
  const slate=0x343e42,bench=0x965b3c
  if(shade){
    for(const s of [-1,1]){
      for(const h of [-1.45,1.45])box(h,1.46,s*3,.16,2.97,.18,slate)
      for(let k=0;k<6;k++)box(s*(1.25-k*.17),1.46,s*3,.071,2.88,.112,slate)
      box(s*.91,.12,s*3,1.07,.13,.14,slate)
      box(0,2.88,s*3,3.1,.27,.22,slate)
      box(s*1.45,2.9,0,.17,.24,6.15,slate)
      // Mount flower boxes on the inside of the slatted end screens.
      box(s*.83,1.31,s*2.77,1.06,.26,.36,bench)
      for(let k=-2;k<=2;k++){
        const w=s*(.83+k*.17)
        b.add(blossom,'base',new Matrix4().makeScale(.19,.16,.17).setPosition(at(w,1.48,s*2.77)),0x769642)
        b.add(blossom,'base',new Matrix4().makeScale(.11,.09,.11).setPosition(at(w,1.62,s*2.77)),k%2?0xf2cb66:0xd65a67)
      }
    }
    for(let i=-11;i<=11;i++)box(0,2.9,i*.25,2.9,.13,.112,0x6e4a38)
  }
  for(const l of [-1.33,1.33]){
    for(const w of shade?[-.71,.68]:[0]){
      for(const s of [-1,1])box(w-.13,.22,l+s*.84,.56,.47,.081,slate)
      for(let n=0;n<4;n++)box(w-.4+n*.16,.48,l,.146,.061,2.13,bench)
      if(w<0)continue
      for(let n=0;n<3;n++)box(w+.21,.6+n*.12,l,.075,.11,2.13,bench)
      for(const s of [-1,1])box(w+.26,.65,l+s*.84,.075,.52,.076,slate)
    }
  }
}

// Broken tree cover between the houses above Seobinggo-ro. Test the
// source footprints, so the same gaps remain at every drawing distance.
function hillsideTrees(b:Batch,land:SeoulLand,i:number,j:number){
  if(i>13||j<11||!land.backgroundTowers)return
  const rng=random(i*34137+j*317)
  const clear=(x:number,z:number,r:number)=>{
    if(!land.plantingClear(x,z,r*2))return false
    for(let u=i-1;u<=i+1;u++)for(let v=j-1;v<=j+1;v++){
      for(const [a,d,w,l,yaw] of land.backgroundTowers[u+','+v]??[]){
        const dx=x-a,dz=z-d
        if(dx*dx+dz*dz>(w+l+2*r)**2)continue
        const c=Math.cos(yaw*.001),s=Math.sin(yaw*.001)
        if(Math.abs(dx*c+dz*s)<w*.5+r&&Math.abs(dz*c-dx*s)<l*.5+r)return false
      }
    }
    return true
  }
  for(let u=0;u<25;u++)for(let v=0;v<25;v++){
    const x=i*250+10*(u+rng()),z=j*250+10*(v+rng())
    if(x-z< -880||x-z>110)continue
    const q=oksuOffset(x,z)
    if(q< -157||q> -59||rng()<.21)continue
    const h=3.4+rng()*6.1,w=h*.94
    if(clear(x,z,w*.58))tree(b,x,land.ground(x,z),z,h,rng,w,h<5.7)
  }
}

export function oksuPark(b:Batch,land:SeoulLand,i:number,j:number){
  if(i<9||i>20||j<6||j>17||!['K3','Kc'].includes(b.course.line.code))return
  if(i<=11&&j>=16)tieIn(b,land,true,i,j)
  if(i<11||j>16)return
  hillsideTrees(b,land,i,j)
  for(let n=1;n<oksuKnots.length;n++){
    const left=oksuKnots[n-1],right=oksuKnots[n]
    if(left>(i-j+1)*250+8||right<(i-j-1)*250-8)continue
    const parts=Math.ceil((right-left)/11)
    let a=cross(left)
    for(let k=1;k<=parts;k++){
      const c=cross(mix(left,right,k/parts)),p=a.at(0,0).lerp(c.at(0,0),.5)
      if(inTile(p.x,p.z,i,j))sectionStrip(b,land,a,c)
      a=c
    }
  }
  walkways(b,i,j)
  if(inTile(5123,1700,i,j))tieIn(b,land,false,i,j)
  if(inTile(3479,2989,i,j))pierGuide(b)
  if(inTile(3577,2881,i,j))trailGuide(b)
  if(inTile(4664,2239,i,j))yongbi(b)
  for(const t of [438,457,525,554,680,718]){
    const p=cross(t).at(9.4,level)
    if(inTile(p.x,p.z,i,j))furniture(b,t,t===457||t===554,t===680)
  }
}
