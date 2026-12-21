import * as T from 'three'
import type {Course} from '../course.ts'
import type {Simulation} from '../simulation.ts'
import {smoothstep} from '../lines.ts'
import {type Batch,type ProfilePoint} from './geometry.ts'
import {bankFoot} from './rail-ground.ts'
import {gapAt} from './way.ts'
import {canvasMap} from './materials.ts'
import {gyeongwonExtra,gyeongwonYard,gyeongwonYardShoulder} from './gyeongwon-yard.ts'
import {dongjakDeck,seobinggoUnderpass} from './gyeongwon-road.ts'
import {gyeongwonVerge} from './gyeongwon-verge.ts'

type Joint=[number,number,number,number] // street x,z, rail-relative deck level, width
type Crossing={name:string,d:number,skew:number,width:number,reach:number,joints:[Joint,Joint],service?:boolean}
const cache=new WeakMap<Course,Crossing[]>()

// Project the pairs of OSM level_crossing nodes onto each service separately.
// Their mean gives the road centre and the difference gives its skew. The
// pavement widths and barriers are estimates from the road and window views.
const sites:[string,string,number,number,number,number,[Joint,Joint]][]=[
  ['백빈','K110',649.1,652.6,.665,6.5, // 4077492290, 4077486488
    [[-1499,4520,-.54,5],[-1547,4557,-.61,5]]],
  ['돈지방','K111',-142.5,-141.9,-.514,7.4, // 8259080171, 3893667702
    [[-527,4774,-.58,5],[-551,4803,-.64,5]]],
  ['서빙고북부','K112',486.6,487.2,-.105,8.3, // 5521387966, 5521387967
    [[1392,5107,-.49,7],[1392,5137,-.50,7]]]
]
export function gyeongwonCrossings(c:Course){
  if(c.line.code!=='Kc')return []
  let rows=cache.get(c)
  if(!rows){
    rows=[]
    for(const [name,code,forward,back,skew,width,joints] of sites){
      const s=c.stations.find(p=>p.stop.code===code)
      if(!s)continue
      const d=s.d+(c.dir===1?forward:-back)
      const reach=Math.abs(skew)*6.7+width*.5*Math.hypot(1,skew)+.72
      rows.push({name,d,skew,width,reach,joints})
    }
    // A separate private access to the storage yard passes below the
    // Dongjak ramps. It crosses the freight spur too. Xvh-pNZYm0U 53–54 s
    // and Yongsan-gu Council minutes uid=27236, not a fourth public street.
    const yard=c.stations.find(s=>s.stop.code==='K112')
    if(yard)rows.push({name:'동작대교 하부',d:yard.d-(c.dir===1?436.3:-437.1),
      skew:.07,width:6.6,reach:5.32,service:true,
      joints:[[462,5129,-.62,5],[470,5202,-.61,6]]})
    cache.set(c,rows)
  }
  return rows
}

export function gyeongwonCuts(c:Course){
  return gyeongwonCrossings(c).flatMap(({d,reach})=>[d-reach,d+reach])
}

// Keep the drainage trough and line fence clear of all three streets.
// The gravel shoulders extend down into the local DEM, including the two
// acute corners of an oblique road.
export function gyeongwonShoulder(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number){
  const mid=(a+z)*.5
  if(gyeongwonYardShoulder(b,a,z,side,axis))return true
  if(!gyeongwonCrossings(b.course).some(p=>Math.abs(p.d-mid)<p.reach))return false
  const edge:ProfilePoint[]=[[1.72,-.31,.55],[2.53,-.44],[3.06,-.48],[4.8,-1.64,.56],[5.9,-3.32,.52]]
  const profile:ProfilePoint[]=side===1?edge:edge.map(([x,y,k])=>[-x,y,k] as ProfilePoint).reverse()
  b.sweep('stone',a,z,profile,0x988b75,2.15,1.2,axis,undefined,false,undefined,0,bankFoot(b,axis,undefined,3.32))
  return true
}

const stripe=new T.BoxGeometry()
const warning=new T.CylinderGeometry(.096,.096,.03,14)
const yellow=0xf0b313,black=0x292b2e,concrete=0x98948b,galvanised=0x959c99
const lit=new T.Color(4.2,.024,.008),dark=new T.Color(0x501410)
type Arm={root:T.Vector3,axis:T.Vector3,side:number,first:number,n:number}
type Motion={d:number,arms:Arm[],base?:T.Matrix4[],booms?:T.InstancedMesh,lamps?:T.InstancedMesh,angle?:number,blink?:number}
const motion=new WeakMap<Batch,Motion>()

// The animation follows the player's train and simulation clock, including
// when the user inspects a crossing from a fixed camera. It is scenic only.
export function crossingPose(distance:number,halfTrain:number,time:number){
  const close=smoothstep(280,170,distance-halfTrain)
  const open=smoothstep(8,65,-distance-halfTrain)
  const raised=Math.max(1-close,open)
  return {angle:raised*1.44,blink:distance<halfTrain+315&&distance> -halfTrain-65?Math.floor(time*2.3)%2:-1}
}
export function updateGyeongwonCrossings(b:Batch,sim:Simulation){
  const m=motion.get(b)
  if(!m)return
  if(!m.booms||!m.lamps){
    for(const mesh of b.group.children)if(mesh instanceof T.InstancedMesh){
      if(mesh.geometry===stripe)m.booms=mesh
      if(mesh.geometry===warning)m.lamps=mesh
    }
    if(!m.booms||!m.lamps)return
    const booms=m.booms
    m.base=Array.from({length:booms.count},(_,i)=>{
      const matrix=new T.Matrix4()
      booms.getMatrixAt(i,matrix)
      return matrix
    })
    if(booms.boundingSphere)booms.boundingSphere.radius+=9
  }
  const {angle,blink}=crossingPose(m.d-sim.position,b.course.halfTrain,sim.elapsed)
  if(angle!==m.angle){
    m.angle=angle
    const rot=new T.Matrix4(),shift=new T.Matrix4(),move=new T.Matrix4(),matrix=new T.Matrix4()
    for(const {root,axis,first,n,side} of m.arms){
      shift.makeTranslation(-root.x,-root.y,-root.z)
      rot.makeRotationAxis(axis,side*angle)
      move.makeTranslation(root.x,root.y,root.z).multiply(rot).multiply(shift)
      for(let i=first;i<first+n;i++)m.booms.setMatrixAt(i,matrix.multiplyMatrices(move,m.base![i]))
    }
    m.booms.instanceMatrix.needsUpdate=true
  }
  if(blink!==m.blink){
    m.blink=blink
    for(let i=0;i<m.lamps.count;i++)m.lamps.setColorAt(i,(i%2)===blink?lit:dark)
    if(m.lamps.instanceColor)m.lamps.instanceColor.needsUpdate=true
  }
}

function gradeCrossing(b:Batch,site:Crossing){
  const {d,skew,width,name}=site
  const rails=[0,gapAt(b.course,d),...(site.service?gyeongwonExtra(b.course,d):[])].sort((a,b)=>a-b)
  const span=(rails.at(-1)!-rails[0])/2,centre=rails[0]+span
  const yaw=Math.atan(skew),co=Math.cos(yaw),si=Math.sin(yaw)
  // u runs along the road and v across the road, relative to the midpoint
  // between the running lines. Reversing the course reverses both axes.
  const at=(u:number,v:number)=>[d+u*si+v*co,centre+u*co-v*si] as const
  const part=(key:string,u:number,v:number,y:number,w:number,h:number,l:number,color:number,roll=0)=>{
    const [s,x]=at(u,v)
    b.box(key,s,x,y,w,h,l,color,yaw,roll)
  }
  const half=width/2,edge=(span+2.34)/co
  // Separate flangeways and recessed dark rubber panels. Rails and wheel
  // contact surface stay untouched. The narrow strips follow the road skew.
  const cuts=[-span-2.42]
  for(const x of rails)for(const rail of [x-centre-.751,x-centre+.751])cuts.push(rail-.113,rail+.113)
  cuts.push(span+2.42)
  for(let k=0;k<cuts.length;k+=2){
    const lo=cuts[k],hi=cuts[k+1],count=Math.ceil((hi-lo)/.22),w=(hi-lo)/count
    for(let i=0;i<count;i++){
      const x=lo+(i+.5)*w,dd=d+skew*x
      b.box('rubber',dd,centre+x,-.126,w+.002,.211,width/co,(i+k)%3?0x575353:0x504f4b)
      for(const sign of [-1,1])b.box('paint',dd+sign*(half-.17)/co,centre+x,-.017,w+.003,.01,.11/co,yellow)
    }
  }
  // Crossbucks, inspection box, contrasting booms and amber clearance
  // gauges match the Baekbin photos in Seoul Media Hub 1503332.
  const m:Motion={d,arms:[]}
  motion.set(b,m)
  for(const s of [-1,1]){
    const end=edge+half*Math.abs(skew)+.18
    const u=s*(end+1.28),v=-s*(half+.32)
    // Fill the triangular shoulders without putting a flat plate over a rail.
    for(let i=0;i<12;i++){
      const q=width*((i+.5)/12-.5)
      const left=edge+s*q*skew
      part('base',s*(left+end)/2,q,-.22,end-left+.08,.35,width/12+.02,0x625f5c)
    }
    // Replace both short street segments removed by the rail envelope.
    // The roads are skewed and taper into the retained street nodes, with
    // just 4 m to the first junction on the south side at Seobinggo.
    const [x1,z1,dy,w1]=site.joints[s*b.course.dir<0?0:1]
    const near=b.coord(...at(s*end,0),-.046)
    const far=new T.Vector3(x1,b.frame(d).y+dy+.018,z1)
    const dir=far.clone().sub(near).setY(0).normalize()
    far.addScaledVector(dir,.51)
    const length=far.distanceTo(near)
    const across=new T.Vector3(dir.z,0,-dir.x)
    const point=(t:number,q:number,y=0)=>{
      const a=b.coord(...at(s*end,s*q),-.046)
      const p=far.clone().addScaledVector(across,q*w1/width)
      const result=a.lerp(p,t/length)
      result.y+=y
      return result
    }
    const strip=(key:string,color:number,lo:number,hi:number,y:number,a=0,z=length)=>
      b.quad(key,point(a,lo,y),point(z,lo,y),point(z,hi,y),point(a,hi,y),color,3)
    strip('base',0x605f5a,-half,half,0)
    strip('paint',0xe0ded5,-half+.25,half-.25,.014,2.04,2.37)
    for(const side of [-1,1]){
      const q=side*(half-.16),rail=side*(half+.54),lip=side*(half+.96)
      strip('paint',yellow,q-.056,q+.056,.014)
      strip('cement',0xa69e90,rail-.49,rail+.49,.076)
      const p=point(0,lip,.076),r=point(length,lip,.076)
      b.quad('cement',p,r,point(length,lip,-2.3),point(0,lip,-2.3),concrete,2)
      if(side===-1)continue
      const stop=Math.min(7,length-.44)
      for(const t of [1.87,stop])b.rod('paint',point(t,rail),point(t,rail,1.05),.035,yellow)
      for(const y of [.34,.67,1])b.rod('paint',point(1.87,rail,y),point(stop,rail,y),.03,yellow)
    }
    const [post,x]=at(u,v)
    b.box('cement',post,x,-.46,.79,1.16,.82,concrete,yaw)
    b.box('paint',post,x,.53,.55,.88,.53,0xe99c24,yaw)
    // Recessed-looking service door on the approach face, below the boom pivot.
    part('rubber',u+s*.278,v,.49,.014,.61,.43,black)
    part('paint',u+s*.287,v,.49,.014,.58,.4,0xe99c24)
    for(const y of [.31,.36,.41])part('rubber',u+s*.296,v,y,.012,.018,.26,black)
    part('steel',u+s*.305,v+s*.14,.62,.036,.105,.035,galvanised)
    b.pole('steel',post,x,2.05,.074,3.86,galvanised)
    for(let i=0;i<7;i++)b.pole('paint',post,x,1.04+.123*i,.082,.122,i%2?yellow:black)
    for(const sign of [-1,1]){
      b.box('rubber',post,x,3.16,.108,.179,1.46,black,yaw,sign*.74)
      b.box('paint',post,x,3.16,.12,.124,1.36,yellow,yaw,sign*.74)
      const [ds,dx]=at(u,v+sign*.169)
      b.place(warning,'light',ds,dx,2.39,1,1,1,dark,yaw,0,Math.PI/2)
      part('rubber',u-s*.125,v+sign*.169,2.39,.21,.289,.32,black)
      part('base',u+s*.072,v+sign*.169,2.53,.31,.035,.281,black)
    }
    const n=2*Math.round(width/.68)
    const step=(width+.44)/n
    for(let i=0;i<n;i++){
      const [pos,q]=at(u,v+s*(i+.5)*step)
      b.place(stripe,'paint',pos,q,.9,.075,.098,step+.001,i%2?yellow:black,yaw)
    }
    const root=b.coord(post,x,.9)
    const axis=b.coord(...at(u+.1,v),.9).sub(root).normalize()
    m.arms.push({root,axis,side:s,first:s<0?0:n,n})
    // Black/yellow suspended height bar across each approach.
    if(name==='백빈'||site.service){
      const bar=s*(end+3.45)
      for(const sign of [-1,1]){
        const [q,t]=at(bar,sign*(half+.86))
        b.pole('steel',q,t,2.03,.114,5.9,galvanised)
      }
      part('steel',bar,0,4.91,.158,.17,width+1.99,galvanised)
      for(const sign of [-1,1])part('steel',bar,sign*half*.7,4.52,.034,.8,.034,galvanised)
      for(let i=0;i<16;i++)part('base',bar,width*((i+.5)/16-.5),4.12,.1,.21,width/16,i%2?black:yellow)
    }
    if(!site.service&&typeof document!=='undefined'&&b.kit.sign){
      const key='Gyeongwon-crossing-'+name
      if(!b.kit.has(key))b.kit.sign(key,canvasMap(384,92,(g,w,h)=>{
        g.fillStyle='#1f4581';g.fillRect(0,0,w,h)
        g.strokeStyle='#eee';g.lineWidth=4;g.strokeRect(4,4,w-8,h-8)
        g.fillStyle='white';g.textAlign='center';g.font='bold 58px sans-serif'
        g.fillText(name+'건널목',w/2,66,w-24)
      }))
      b.ownSign(key)
      part('base',u,v,4.05,.085,.33,1.34,0x434241)
      b.face(key,...at(u+.048*s,v),4.05,1.32,.313,yaw+s*Math.PI/2)
    }
  }
  if(site.service)dongjakDeck(b,d)
  if(name!=='백빈')return
  // Small keeper's cabin and blue pitched shed on opposite corners of
  // Baekbin. Local coordinates keep them on the same side in reverse.
  const side=b.course.dir
  // Clear of a train on the nearer track, across the skew.
  const u=side*12.1,v=side*5.86
  part('cement',u,v,-.7,3.07,1.46,3.43,concrete)
  part('base',u,v,1.21,2.84,2.54,3.13,0xd7c9a9)
  part('base',u,v,2.6,3.34,.32,3.62,0x245791)
  for(const sign of [-1,1]){
    part('rubber',u+1.43*sign,v,1.61,.052,1.18,2.72,0x233643)
    part('rubber',u,v+1.574*sign,1.61,2.53,1.18,.052,0x25434e)
    for(const q of [-.51,.51]){
      part('base',u+1.48*sign,v+q,1.61,.061,1.24,.069,0xe0d7c4)
      part('base',u+q,v+1.612*sign,1.61,.063,1.24,.066,0xe0d7c4)
    }
  }
  const back=-side*17.1,corner=-side*7.95
  part('base',back,corner,.45,8.59,3.57,6.86,0xb09065)
  for(let i=0;i<14;i++)part('base',back,corner,2.27+i*.084,8.6,.089,6.85-i*.487,0xcba373)
  for(const sign of [-1,1]){
    part('paint',back,corner+sign*1.91,2.86,9.2,.16,4.1,0x38566b,-sign*.33)
    part('rubber',back+sign*2.13,corner+side*3.44,1.29,2.18,1.34,.04,0x313638)
    for(const x of [-1,0,1])part('steel',back+sign*2.13+x,corner+side*3.48,1.3,.052,1.36,.06,galvanised)
  }
}

export function gyeongwonRiver(b:Batch,a:number,z:number){
  const c=b.course
  if(c.line.code!=='Kc')return
  gyeongwonYard(b,a,z)
  gyeongwonVerge(b,a,z)
  seobinggoUnderpass(b,a,z)
  for(const p of gyeongwonCrossings(c))if(p.d>=a&&p.d<z)gradeCrossing(b,p)
}
