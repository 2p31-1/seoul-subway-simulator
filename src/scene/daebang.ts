import type {Course} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import {underpass} from '../seoul/daebang-profile.ts'
import type {Batch} from './geometry.ts'

// Between Noryangjin and Singil the Gyeongbu main pair drops below the four
// Line 1 tracks and passes underneath. Every service draws the pair it runs
// on itself and the others from the mapped yard tracks, so the rail levels
// of both have to be known here. Centres of the main and of the local pair,
// [x, z, rail level], every 50 m from 400 m past the Noryangjin stop.
type Point=[x:number,z:number,y:number]
const main:Point[]=[
  [-3630.9,5783.9,26],[-3679.9,5776,26.1],[-3728.3,5763.9,26],[-3776.5,5750.6,25.5],[-3824.9,5737.6,25],
  [-3873.8,5726.3,24.4],[-3923.5,5719.4,23.9],[-3973.7,5718.4,23.4],[-4023.8,5723,22.8],
  [-4073.2,5732.2,22.3],[-4121.7,5744.9,21.7],[-4169.6,5759.5,21.2],[-4217.4,5774.3,20.7],
  [-4265.2,5788.9,20.1],[-4312.9,5803.9,19.9],[-4360.4,5819.8,19.9],[-4407.8,5836.4,19.9],
  [-4455.2,5851.9,19.9],[-4503.3,5864.1,19.9],[-4552.4,5870.8,19.9],[-4602,5871.8,19.9],
  [-4651.7,5867.9,19.9],[-4700.8,5859.4,19.9],[-4748.8,5846.3,20.1],[-4795.4,5828.8,20.4],[-4840,5807,20.6],
  [-4882.2,5780.8,20.8],[-4921.7,5750.6,21],[-4958.9,5717.5,21.3],[-4994.6,5682.4,21.5],
  [-5029.6,5646.5,21.7],[-5065.3,5611.2,22],[-5102.8,5578.1,22.2],[-5143,5548.3,22.3]
]
const local:Point[]=[
  [-3629.8,5799.5,26],[-3679.8,5801.3,26.1],[-3729.8,5802.8,26.2],[-3779.7,5804.1,26.3],
  [-3829.7,5805.5,26.4],[-3879.7,5807,26.5],[-3929.7,5808.5,26.6],[-3979.6,5810,26.7],[-4029.6,5811.5,26.8],
  [-4079.6,5813.1,26.9],[-4129.6,5814.7,27],[-4179.6,5816.7,27],[-4229.5,5819,27.1],[-4279.5,5821.8,27.2],
  [-4329.4,5824.8,27.3],[-4379.3,5827.7,27.4],[-4429.2,5830.2,27.5],[-4479.1,5832.5,27.5],
  [-4529,5834.5,27.5],[-4579,5836.1,27.5],[-4629,5836.4,27.5],[-4678.6,5833,27.5],[-4727.3,5823.5,27.2],
  [-4774.5,5807.8,26.7],[-4819.3,5786.2,26.2],[-4861.2,5759.3,25.7],[-4900,5728,25.2],[-4936.4,5693.8,24.7],
  [-4971.7,5658.4,24.2],[-5006.8,5622.7,23.7],[-5042.7,5587.8,23.2],[-5080.2,5554.6,22.7],[-5120,5524,22.3],
  [-5162,5496.7,22.3]
]
const [nx,nz]=underpass.north,[sx,sz]=underpass.south
const length=Math.hypot(sx-nx,sz-nz),tx=(sx-nx)/length,tz=(sz-nz)/length
// Outside of the walls, top of the roof slab.
const half=7.6,roof=26.5

// Foot of the perpendicular: distance to the right of travel and level.
function beside(road:Point[],x:number,z:number){
  let best=Infinity,offset=0,y=0
  for(let i=1;i<road.length;i++){
    const [a,b,h]=road[i-1],[u,v,k]=road[i]
    const dx=u-a,dz=v-b,l=dx*dx+dz*dz
    const f=((x-a)*dx+(z-b)*dz)/l
    if(f<-.05&&i===1||f>1.05&&i===road.length-1)continue
    const t=Math.max(0,Math.min(1,f)),px=x-a-dx*t,pz=z-b-dz*t,r=px*px+pz*pz
    if(r<best){best=r;y=mix(h,k,t);offset=(pz*dx-px*dz)/Math.sqrt(l)}
  }
  return {distance:Math.sqrt(best),offset,y}
}

// Walk along the main pair from a point beside it, southwards when positive.
function walk(x:number,z:number,s:number){
  let from=0,best=Infinity,d=0
  const at=main.map(([u,v],i)=>{
    if(i)d+=Math.hypot(u-main[i-1][0],v-main[i-1][1])
    return d
  })
  for(let i=1;i<main.length;i++){
    const [a,b]=main[i-1],[u,v]=main[i],l=at[i]-at[i-1]
    const f=Math.max(0,Math.min(1,((x-a)*(u-a)+(z-b)*(v-b))/(l*l)))
    const r=Math.hypot(a+(u-a)*f-x,b+(v-b)*f-z)
    if(r<best){best=r;from=at[i-1]+f*l}
  }
  const t=from+s
  let i=1
  while(i<main.length-1&&at[i]<t)i++
  const [a,b]=main[i-1],[u,v]=main[i],l=at[i]-at[i-1],f=(t-at[i-1])/l
  return {x:mix(a,u,f),z:mix(b,v,f),dx:(u-a)/l,dz:(v-b)/l}
}

// Metres past the north mouth.
const past=(x:number,z:number)=>(x-nx)*tx+(z-nz)*tz

/** Rail level of a mapped track beside the player in this stretch. */
export function daebangRail(c:Course,x:number,z:number){
  if(!c.track.han||x>-3600||x<-5200||z<5480||z>5900)return
  // The map leaves out tracks in a tunnel, so between the mouths it shows
  // the upper ones only.
  const low=beside(main,x,z),s=past(x,z)
  if(low.distance<4.6&&(s<3||s>length-3))return low.y
  // The express pair lies 6 to 18 m to the left of the local centre line.
  const high=beside(local,x,z)
  if(high.offset>-21&&high.offset<5&&high.distance<21)return high.y
}
/** Level of the roof slab, for a piece of track centred over the underpass.
 * The margin takes in pieces that overlap the edge at a shallow angle. */
export function underpassRoof(x:number,z:number){
  const s=past(x,z)
  return s>=0&&s<=length&&beside(main,x,z).distance<=half+4?roof:undefined
}
/** Keep the ground below the ballast of the descending main pair. */
export function daebangCut(c:Course,x:number,z:number,ground:number){
  if(!c.track.han||x>-3600||x<-5200||z<5380||z>6000)return ground
  const {distance,y}=beside(main,x,z)
  return Math.min(ground,mix(y-1.5,ground,smoothstep(45,110,distance)))
}

// Reinforced concrete box with a parapet over each mouth and retaining
// walls beside the ramps. Everything except the plan position is estimated.
export function daebangUnderpass(b:Batch,a:number,z:number){
  const c=b.course,han=c.track.han
  if(!han||Math.abs((a+z)/2-(han.noryangjin+c.dir*1140))>400)return
  const concrete=0x9b988f,cap=0xb4b1a6
  const owns=(s:number)=>{
    const p=walk(nx,nz,s)
    let d=han.noryangjin+c.dir*(1090+s)
    for(let i=0;i<6;i++){
      const q=c.frame(d)
      d+=(p.x-q.x)*q.dx+(p.z-q.z)*q.dz
    }
    return d>=a&&d<z
  }
  const block=(key:string,s:number,q:number,bottom:number,top:number,w:number,l:number,color:number)=>{
    const p=walk(nx,nz,s)
    b.block(key,p.x-p.dz*q,(bottom+top)/2,p.z+p.dx*q,w,top-bottom,l,color,Math.atan2(p.dx,p.dz))
  }
  const parts=28,step=length/parts
  for(let i=0;i<parts;i++){
    const s=(i+.5)*step
    if(!owns(s))continue
    for(const side of [-1,1])block('cement',s,side*(half-.4),18.4,roof-.7,.8,step+.1,concrete)
    block('cement',s,0,roof-.7,roof,2*half,step+.1,concrete)
  }
  for(const [mouth,out] of [[0,-1],[length,1]]){
    if(!owns(mouth))continue
    block('cement',mouth+out*.3,0,roof-.7,roof+.75,2*half+1.6,.6,0xa6a399)
    block('cement',mouth+out*.34,0,roof+.75,roof+.93,2*half+1.9,.8,cap)
    for(const side of [-1,1])block('steel',mouth+out*.3,side*(half-1),roof+.93,roof+1.95,.06,.06,0x687073)
    for(const y of [roof+1.4,roof+1.9])block('steel',mouth+out*.3,0,y,y+.05,2*half,.05,0x687073)
    // The box is modelled for the train inside it only. Close it off to
    // everybody else a few metres behind the mouth.
    if(han.road!=='main')block('rubber',mouth-out*5,0,18.4,roof-.7,2*half-1.6,.3,0x15171a)
    for(let i=0;i<18;i++){
      const s=mouth+out*(1.85+2.5*i),top=mix(roof+.3,20.9,smoothstep(0,45,2.5*i))
      for(const side of [-1,1]){
        block('cement',s,side*(half+.1),18.4,top,.6,2.7,concrete)
        block('cement',s,side*(half+.1),top,top+.14,.76,2.7,cap)
      }
    }
  }
}
