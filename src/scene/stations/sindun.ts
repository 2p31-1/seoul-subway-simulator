import {LatheGeometry,Vector2} from 'three'
import {Batch,HALF,PI,random} from '../geometry.ts'
import type {ProfilePoint} from '../geometry.ts'
import {crossBeam} from './cross-beam.ts'
import {bankSurface,railFoot} from '../rail-ground.ts'
import {tree} from '../seoul-facades.ts'
import {gapAt} from '../way.ts'
import type {signs} from '../signs.ts'
import type {Course,Platform} from '../../course.ts'

// Sindundoyechon. The platforms lie in a cutting between walls of moulded
// stone, and the ticket hall crosses the tracks one floor above the street.
// Sources are in docs/seoul-gyeonggang-platforms.md. Levels are estimated
// from the ground around the station, stairs and catenary, in metres.
type Labels=ReturnType<typeof signs>
type Apron={left:number,right:number,fence:number}
export const sindun=(c:Course,st:Platform)=>c.line.code==='Kh'&&st.stop.code==='K416'

const cream=0xe6dfc9,silver=0xb9bdbe,green=0x4f8f82,orange=0xd98a4c,stone=0xe2ddd6
const floor=7.62

// Natural ground above the rail, by distance towards Yeoju from the stop.
const ground:[number,number][]=[[-280,9.6],[-200,6.4],[-120,5],[-60,4.6],[60,4.3],[200,4.2],[260,3.4],[310,1.8],[345,.4]]
export function cutTop(u:number){
  if(u<=ground[0][0])return ground[0][1]
  for(let i=1;i<ground.length;i++){
    const [q,y]=ground[i],[p,h]=ground[i-1]
    if(u<=q)return h+(y-h)*(u-p)/(q-p)
  }
  return 0
}
/** Reach of the terrain cut beside the walls, instead of a broad valley. */
export function walledCut(c:Course,d:number):[number,number]|undefined{
  if(c.line.code!=='Kh')return
  const st=c.stations.find(s=>s.stop.code==='K416')
  if(!st)return
  const u=(d-st.d)*c.dir
  return u>-300&&u<345?[34,84]:undefined
}

// Two legs where the line runs on a bank above the paddies although the
// straight ground estimate between the stations lies well above it: past
// this cutting (y1SC3C0GhiI 1761-1815 s) and from the Omokcheon tunnel to
// Eocheon (9Ea7jFvnkZQ 18-36 s).
const fields:Record<string,[station:string,from:number,to:number]>={Kh:['K416',0,1650],Kd:['K247',1250,3950]}
export const openFields=(c:Course,d:number)=>{
  const [code,from,to]=fields[c.line.code]??[]
  const st=code&&c.stations.find(s=>s.stop.code===code)
  if(!st)return false
  const u=(d-st.d)*c.dir
  return u>=from!&&u<to!
}

// Hall outline from the map, as in gyeonggang.ts: 30 m along the line and
// 43 m across it, with the street front on the right towards Yeoju.
const hall={from:4,to:34,near:-12.5,far:30.5}
export const sindunHall=(c:Course,st:Platform,d:number)=>{
  const u=(d-st.d)*c.dir
  return sindun(c,st)&&u>hall.from-.3&&u<hall.to+.3
}
const crown:[number,number][]=[[-15.7,9.6],[-15.7,11.9],[-14.8,12.9],[-10,13.8],[-4,14.2],[4,14.2],[10,13.8],[14.8,12.9],[15.7,11.9],[15.7,9.6]]
const pot=new LatheGeometry([[0,0],[1.3,0],[2.1,.8],[2.5,1.9],[2.35,2.9],[1.7,3.6],[1.62,3.8],[2.02,4.05],[1.9,4.1],[1.45,3.8]].map(([x,y])=>new Vector2(x,y)),28)

/** The canopies stop at the hall, which covers the platforms itself. The one
 * on the side of Pangyo also gives way to the stairs just before it. */
export const sindunRoof=(c:Course,st:Platform,a:number,z:number):[number,number,{a:number,z:number}][]=>{
  const near=st.d+c.dir*hall.from,far=st.d+c.dir*hall.to,stairs=st.d-c.dir*1.5
  const open={a:Math.min(near,stairs),z:Math.max(near,stairs)}
  return c.dir>0?[[a,near,open],[far,z,open]]:[[a,far,open],[near,z,open]]
}

export function sindunStation(b:Batch,st:Platform,aprons:Apron[],labels:Labels,a:number,z:number,f:number){
  const dir=b.course.dir,d=(u:number)=>st.d+dir*u
  for(const {left,right,fence} of aprons){
    const wall=fence<0?left:right,center=(left+right)/2
    retaining(b,a,z,wall,fence,f,st)
    rise(b,st,center+fence*1.42,fence,f,labels)
  }
  cutting(b,st,a,z)
  building(b,st,aprons,labels,d,dir,f)
}

// The wall is cast in large irregular blocks. Ribs mark the joints.
function retaining(b:Batch,a:number,z:number,x:number,s:number,f:number,st:Platform){
  const c=b.course,top=(d:number)=>cutTop((d-st.d)*c.dir)+.55
  const land=(d:number,q:number)=>Math.min(top(d)-.55,railFoot(c,d,q,top(d)-1.4)+.85)
  // The moulded stones are read at 5 m, near the middle of the wall's range.
  const face:ProfilePoint[]=[[x+s*.06,-1],[x+s*.06,5],[x+s*.46,5.4],[x+s*.46,4.8]]
  b.sweep('wall-rubble',a-.5,z+.5,face,stone,2,4,undefined,undefined,false,undefined,0,(d,_,y)=>y<0?y:y===4.8?top(d)-.6:top(d))
  for(let d=a+3.6;d<z;d+=3.6)b.box('cement',d,x+s*.05,(top(d)+f)/2,.05,top(d)-f,.03,0x9b958d)
  b.sweep('steel',a,z,[[x-s*.02,f+.62],[x-s*.1,f+.62],[x-s*.1,f+.68]],0x9aa0a0)
  const turf:ProfilePoint[]=[[x+s*.4,1],[x+s*5,1],[x+s*37,0]]
  b.sweep(bankSurface(b),a-.5,z+.5,s>0?turf:turf.reverse(),0xffffff,23,5,undefined,undefined,false,undefined,0,(d,q,y)=>y===1?top(d)-.5:land(d,q))
  // Mesh fence on the coping.
  for(const h of [.62,1.12,1.62])b.sweep('steel',a,z,[[x+s*.24,h],[x+s*.28,h+.03]],0x5f7f6c,2,8,undefined,undefined,false,undefined,0,(d,_,y)=>top(d)+y)
  for(let d=a+1;d<z;d+=2.4)b.box('steel',d,x+s*.26,top(d)+.86,.05,1.72,.05,0x5f7f6c)
}

// Beyond the platforms a low wall holds the foot of the planted slope.
function cutting(b:Batch,st:Platform,a:number,z:number){
  const c=b.course,dir=c.dir,mouth=st.d-dir*272,end=st.d+dir*338
  const runs=dir>0?[[mouth,a-.5],[z+.5,end]]:[[end,a-.5],[z+.5,mouth]]
  for(const [u,v] of runs)for(const s of [-1,1]){
    const top=(d:number)=>cutTop((d-st.d)*dir)
    const edge=(d:number)=>s<0?-4.3:gapAt(c,d)+4.3
    const stretch=(d:number)=>Math.max(.05,top(d)/4.4)
    const curb=(d:number)=>Math.min(1.05,top(d))
    const side=(points:ProfilePoint[])=>s>0?points:points.map(([x,y,k])=>[-x,y,k] as ProfilePoint).reverse()
    b.sweep('cement',u,v,side([[0,-1.2],[0,1],[.3,1],[.3,.4]]),0xa9a79d,2.4,5,edge,undefined,false,undefined,0,
      (d,_,y)=>y===1?curb(d):y)
    b.sweep(bankSurface(b),u,v,side([[.3,1],[3.2,2],[6.4,3],[10,4],[31,5]]),0xffffff,23,5,edge,undefined,false,stretch,0,
      (d,x,y)=>y===1?curb(d)-.06:y===2?curb(d)+(top(d)-curb(d))*.52:y===3||y===4?top(d):
        Math.min(top(d),railFoot(c,d,edge(d)+x*stretch(d),top(d)-1.1)+.85))
    if(!b.kit.has('Seoul foliage'))continue
    // Thickets cover both slopes. Past the road bridge the left one carries
    // full trees (y1SC3C0GhiI 1746-1764 s, 1668-1680 s).
    const from=Math.ceil((u-st.d)*dir/1.7),to=Math.floor((v-st.d)*dir/1.7)
    for(let i=Math.min(from,to);i<=Math.max(from,to);i++){
      const rng=random(Math.imul(i+400,2654435761)^(s*dir>0?0x31a7:0x6c05)),d=st.d+dir*(i+rng()*.8)*1.7
      if(d<u+1||d>v-1||top(d)<.8||Math.abs(i*1.7-147)<9||Math.abs(i*1.7+157)<12)continue
      const tall=s*dir<0&&i>90
      for(const [t,h] of [[1.4,.9],[3.6,1.2],[6,tall?2.6:1.5],[9,tall?4.2:2.1]]){
        const x=t+rng()*1.8,height=h*(.8+rng()*.7),salt=rng()*4294967296
        if(rng()<.2)continue
        const f=Math.min(1,(x-.3)/6.1),p=b.coord(d,edge(d)+s*x*stretch(d),curb(d)+(top(d)-curb(d))*f)
        tree(b,p.x,p.y,p.z,height,random(salt),1.4+height*.5+rng()*.6,true)
      }
    }
  }
}

// Escalator and steps climb towards the hall under a glazed lean-to.
function rise(b:Batch,st:Platform,x:number,s:number,f:number,labels:Labels){
  const dir=b.course.dir,d=(u:number)=>st.d+dir*u,start=-3.6,run=13.4,n=40
  const up=(u:number)=>f+(floor-f)*Math.max(0,Math.min(1,(u-start)/run))
  for(let i=0;i<n;i++){
    const u=start+(i+.5)*run/n,h=up(start+(i+1)*run/n)
    b.box('cement',d(u),x-s*.62,(f+h)/2,1.1,h-f,run/n+.006,0xa8a59d)
    if(i%2===0)b.box('steel',d(u),x+s*.62,h-.12,.98,.3,2*run/n,0x3d4143)
  }
  for(const q of [-1.2,-.04,1.16]){
    b.rod('rubber',b.coord(d(start),x+s*q,f+.98),b.coord(d(start+run),x+s*q,floor+.98),.04,0x25282a)
    b.rod('steel',b.coord(d(start),x+s*q,f+.5),b.coord(d(start+run),x+s*q,floor+.5),.025,0xc2c6c5)
  }
  for(const q of [-1.22,1.2]){
    const p=b.coord(d(start),x+s*q,f+.05),r=b.coord(d(start+run),x+s*q,floor+.05)
    const t=b.coord(d(start+run),x+s*q,floor+2.6),v=b.coord(d(start),x+s*q,f+2.6)
    b.quad('glass',p,r,t,v,0x7fb0a5)
    b.quad('glass',v,t,r,p,0x7fb0a5)
    for(let i=0;i<=6;i++){
      const u=start+run*i/6
      b.box('paint',d(u),x+s*q,up(u)+1.35,.09,2.7,.09,silver)
    }
    b.rod('paint',v,t,.07,silver)
  }
  // Metal roof over the steps, seen from the hall windows.
  const lid=(u:number,q:number)=>b.coord(d(u),x+s*q,up(u)+2.72)
  b.quad('base',lid(start-.8,-1.5),lid(start+run,-1.5),lid(start+run,1.4),lid(start-.8,1.4),silver)
  b.quad('base',lid(start-.8,1.4),lid(start+run,1.4),lid(start+run,-1.5),lid(start-.8,-1.5),0xd2d0c6)
  const sign=d(start-.7)
  b.box('rubber',sign,x,f+2.62,2.35,.5,.16,0x172336)
  b.face(labels.exit,sign-dir*.09,x,f+2.62,2.28,.46,dir>0?0:PI)
  for(const q of [-.8,.8])b.pole('steel',sign,x+q,f+3.2,.024,.7,0x8b8f90)
  b.box('bumps',d(start-.6),x,f+.013,2.3,.026,.4)
}

function building(b:Batch,st:Platform,aprons:Apron[],labels:Labels,d:(u:number)=>number,dir:number,f:number){
  const {from,to,near,far}=hall,um=(from+to)/2,x=(q:number)=>dir*q,rng=random(416)
  const gap=gapAt(b.course,st.d),street=cutTop(um)
  const slab=(u:number,v:number,l:number,r:number)=>b.box('cement',d((u+v)/2),(l+r)/2,7.04,r-l,1.04,v-u,0x9d9b94)
  const lo=Math.min(x(near),x(far)),hi=Math.max(x(near),x(far))
  slab(from+7.2,to,lo,hi)
  // The stairs come up through the slab above the outer half of each side.
  const inner=aprons.map(p=>(p.left+p.right)/2).sort((p,q)=>p-q)
  slab(from,from+7.2,inner[0]+.1,inner[1]-.1)
  // Cream panels under the slab over both platforms, clear of the stairs.
  for(const p of aprons){
    const mid=(p.left+p.right)/2,s=p.fence,edge=s>0?p.left:p.right,wall=s>0?p.right:p.left
    for(const [u,v,end] of [[from,from+7.2,mid],[from+7.2,to,wall]])
      b.box('paint',d((u+v)/2),(edge+end)/2,6.47,Math.abs(end-edge),.09,v-u,0xe9e2cb)
    // Dark bands across the floor, as under the canopies.
    for(let u=from+1.5;u<to;u+=2.95)b.box('granite',d(u),mid-(u<from+10?s*1.05:0),f+.004,p.right-p.left-(u<from+10?4.9:2.7),.016,.6,0x626365)
  }
  for(let u=from+2;u<to;u+=4)b.box('paint',d(u),gap/2,6.42,inner[1]-inner[0],.2,.3,0x8d8f8c)
  for(const u of [from+8.2,from+19,to-1.2])for(const q of [inner[0]-2.6,inner[1]+2.6])
    b.box('base',d(u),q,2.6,.62,7.9,.62,0xd9d8d0)

  // Silver roof curved along the line and turned down over both ends.
  const p=(i:number,q:number,off=0)=>b.coord(d(um+crown[i][0]),x(q),crown[i][1]+off)
  for(let i=1;i<crown.length;i++){
    b.quad('steel',p(i-1,near-.7),p(i,near-.7),p(i,far+.7),p(i-1,far+.7),silver)
    b.quad('steel',p(i-1,far+.7),p(i,far+.7),p(i,near-.7),p(i-1,near-.7),silver)
  }
  for(let i=1;i<crown.length;i++)for(let k=0;k<=14;k++){
    const q=near-.7+(far-near+1.4)*k/14
    b.rod('steel',p(i-1,q,.03),p(i,q,.03),.045,0xa4a9ab)
  }

  // Street and rear fronts under the curve.
  for(const [q,front] of [[far,true],[near,false]] as [number,boolean][]){
    const o=front?1:-1,s=o*dir
    const at=(u:number,y:number,out=0)=>b.coord(d(um+u),x(q+o*out),y)
    for(let i=2;i<crown.length-1;i++){
      const [u,h]=crown[i-1],[v,k]=crown[i]
      b.quad('base',at(u,7.4),at(v,7.4),at(v,k),at(u,h),cream)
      b.quad('base',at(u,h),at(v,k),at(v,7.4),at(u,7.4),cream)
    }
    b.box('glass',d(um-1),x(q+o*.06),9.1,.08,2.5,front?25:20,green)
    for(let j=-8;j<=8;j++)b.box('steel',d(um-1+j*1.5),x(q+o*.11),9.1,.07,2.5,.07,0xd4d8d6)
    b.box('steel',d(um-1),x(q+o*.11),9.1,.08,.07,front?25:20,0xd4d8d6)
    // Fired tiles are set at random between the plain panels.
    for(let j=0;j<(front?46:18);j++){
      const u=-14+rng()*28,y=10.7+rng()*(3-Math.abs(u)*.12)
      b.box('base',d(um+u),x(q+o*.03),y,.05,.62,.42,rng()<.7?orange:0xc9a27c)
    }
    b.box('base',d(um),x(q-o*.4),(street+7.2)/2-.6,.8,8.4-street,30,0xdcd9cf)
    for(let j=-6;j<=6;j++)b.box('steel',d(um+j*2.2),x(q+o*.05),street+1.9,.08,1.05,1.9,0x9ea3a3)
    b.box('paint',d(um),x(q+o*.06),street+3,.1,.16,30,0xf0eee6)
    b.box('steel',d(um-2),x(q+o*.12),11.95,.1,.1,14,silver)
    b.face(labels.exterior,d(um-2),x(q+o*.2),12.1,10.5,2.1,s*HALF)
  }
  // Ends over the railway with a long window band.
  for(const u of [from,to]){
    const o=u===from?-1:1
    const span=hi-lo,mid=(lo+hi)/2
    b.box('base',d(u),mid,8,span,1.2,.3,cream)
    b.box('base',d(u),mid,11.2,span,1.6,.3,cream)
    b.box('glass',d(u),mid,9.5,span,1.9,.12,0x86aaa6)
    for(let k=0;k<=28;k++)b.box('steel',d(u+o*.08),lo+span*k/28,9.5,.09,1.9,.12,0xe2e4e0)
  }
  // The street floor stands clear of the wall beside the platform.
  const wall=Math.max(...aprons.map(o=>dir>0?o.right:-o.left))+.9
  const depth=far-wall
  b.box('base',d(um),x(wall+depth/2),(street+6.5)/2-.5,depth-.9,7.5-street,29.4,cream)

  // Glazed lift, entrance at the end of the hall and the potter's jar.
  const lift=x(far+2),top=13.2
  b.box('glass',d(um+12.6),lift,(street+top)/2,3.5,top-street,3.3,0x9fc8c0)
  for(const k of [-1,1])for(const o of [-1,1])b.box('steel',d(um+12.6+k*1.65),lift+o*1.75,(street+top)/2,.16,top-street,.16,0xd5d9d7)
  for(let y=street+2.4;y<top;y+=2.4)b.box('steel',d(um+12.6),lift,y,3.6,.12,3.4,0xd5d9d7)
  b.box('steel',d(um+12.6),lift,top+.1,3.9,.2,3.7,silver)
  for(const o of [-1,1]){
    const door=d(um+o*15.3),q=x(far-6)
    b.box('rubber',door,q,street+1.5,4.6,3,.5,0x33393a)
    b.box('base',door+dir*o*.1,q+2.7*dir,street+1.6,.8,3.2,.7,0xe0b43f)
    b.box('paint',door+dir*o*.35,q,street+3.3,5.4,.62,.16,0x1d53a4)
    b.box('steel',door+dir*o*2.2,q,street+3.9,7,.16,4,0x596066)
    for(const k of [-1,1])b.pole('steel',door+dir*o*3.8,q+k*3,street+1.95,.13,3.9,0x596066)
  }
  const jar=x(far+9.5)
  b.pole('granite',d(um-4),jar,street+.1,3.9,.5,0xb7b4ac)
  b.pole('base',d(um-4),jar,street+.16,3.5,.5,0x607548)
  b.place(pot,'base',d(um-4),jar,street+.36,1,1,1,0x74503a)
  crossBeam(b,'base',d(um-4)+dir*2,jar,street+3.7,jar-dir*3.4,street+1.2,.8,.7,0x8d6340)
  b.box('granite',d(um),x(far+8.4),street-.82,16,1.6,36,0xc4bdb1)
}
