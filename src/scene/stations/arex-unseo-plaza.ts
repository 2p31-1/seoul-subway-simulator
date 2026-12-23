import {MeshStandardMaterial,RepeatWrapping,SRGBColorSpace} from 'three'
import {canvasMap} from '../materials.ts'
import {random} from '../geometry.ts'
import {pine} from '../pine.ts'
import {railStreet} from '../rail-ground.ts'
import {across,along,type Shed} from './arex-parts.ts'
import {bar,mass,panel,pillar,spot,type Spot} from './arex-hall-parts.ts'

// Ground in front of Unseo on both sides of the line. The town side is a broad
// square of tan and pink slabs with grey bands and pines at its flanks
// (photos 24754, 20268, 40813 and 46911). Beyond the expressway a brick square
// leads to the way under the road, below a green glass roof that falls in an
// arc, with a glazed lift beside it (19214 and 25262). The map has no outline
// of either square. Their sizes and the place of the far entrance are estimates.
const street=(s:Shed,t:number,q:number)=>railStreet(s.b.course,along(s,t),across(s,q),-7.3)
const frame=0xc9cdca,green=0x4f8f80

export function paving(s:Shed,key:string,unit:number,tones:readonly string[],joint:string){
  const {kit}=s.b
  if(kit.has(key))return key
  if(typeof document==='undefined')return 'cement'
  const rng=random(808+unit*10),map=kit.keep(canvasMap(512,512,(p,w,h)=>{
    const n=Math.round(4/unit),m=w/n
    p.fillStyle=joint;p.fillRect(0,0,w,h)
    for(let i=0;i<n;i++)for(let j=0;j<n;j++){
      // The first tone fills most of the ground.
      p.fillStyle=tones[rng()<.62?0:Math.floor(rng()*tones.length)]
      p.fillRect(i*m+.7,j*m+.7,m-1.4,m-1.4)
    }
  }))
  map.wrapS=map.wrapT=RepeatWrapping;map.colorSpace=SRGBColorSpace
  kit.set(key,new MeshStandardMaterial({map,roughness:.82}))
  return key
}
/** Paving that follows the ground, in cells of about five metres. */
export function court(s:Shed,key:string,a:number,z:number,from:number,to:number,lift:number,color:number,level=street){
  const n=Math.max(1,Math.ceil((z-a)/5)),m=Math.max(1,Math.ceil(Math.abs(to-from)/5))
  const at=(i:number,j:number):Spot=>{
    const t=a+(z-a)*i/n,q=from+(to-from)*j/m
    return [t,q,level(s,t,q)+lift]
  }
  for(let i=0;i<n;i++)for(let j=0;j<m;j++)panel(s,key,at(i,j),at(i+1,j),at(i+1,j+1),at(i,j+1),color,4)
}

export function unseoPlaza(s:Shed){
  const {b}=s,rng=random(4208)
  const slabs=paving(s,'Unseo slabs',.5,['#b9a895','#b39a8b','#a99f93','#c2b4a3','#a88f82'],'#8f857a')
  const plain=slabs==='cement'
  court(s,slabs,-35,35,36.5,78,.07,plain?0x9c8b82:0xd6c6c2)
  for(const q of [47,62])court(s,'cement',-35,35,q,q+1.6,.085,0x77787a)
  for(const t of [-18,17])court(s,'cement',t,t+1.6,36.5,78,.09,0x77787a)
  court(s,'cement',-1.2,-.85,36.5,78,.095,0xd6a534)
  // Beds with pines beside the two low points of the roof.
  for(const k of [-1,1]){
    court(s,'cement',k<0?-47:36,k<0?-36:47,41,62,.12,0x6d5f45)
    for(let i=0;i<8;i++){
      const t=k*(37.4+rng()*8.4),q=42.5+i*2.4+rng(),p=spot(s,[t,q,street(s,t,q)])
      pine(b,p.x,p.y,p.z,5.6+rng()*2.6,rng)
    }
    for(const q of [44,57,70]){
      const t=k*23,y=street(s,t,q)
      pillar(s,'paint',t,q,y-.3,y+4.6,.07,0x4b4f52)
      mass(s,'paint',t,q,y+4.65,.5,.12,.5,0x4b4f52);mass(s,'lamp',t,q,y+4.57,.4,.05,.4,0xfff4de)
    }
    // Hand rails where the ground steps down to the doors.
    for(const o of [0,1.5]){
      const t=k*(9+o),y=street(s,t,38)
      for(const h of [.5,.92])bar(s,[t,36.6,y+h],[t,39.4,y+h],.03,0xbfc4c6,'steel')
      for(const q of [36.6,38,39.4])bar(s,[t,q,y-.1],[t,q,y+.92],.03,0xbfc4c6,'steel')
    }
  }
  for(const t of [-12.6,-4.6,4.2,12.2]){
    const y=street(s,t,37.4)
    pillar(s,'base',t,37.4,y,y+.42,.52,0x2c2e30);pillar(s,'cement',t,37.4,y+.42,y+.46,.46,0x7c5b3c)
  }
  // Station pole at the road.
  const y=street(s,12,74)
  mass(s,'base',12,74,y+2.6,.36,5.4,1.05,0x24272a)
  mass(s,'base',12,74.19,y+4.55,.02,.5,.5,0x2b6cb5)
  b.face(s.labels.pole,along(s,12),across(s,74.2),y+3,.72,2.2,Math.PI/2*b.course.dir)
  underpass(s)
}

function underpass(s:Shed){
  const t0=18.8,t1=25.2,mouth=-75.5,foot=-63.8,y=street(s,22,mouth),long=foot-mouth
  const bricks=paving(s,'Unseo bricks',.25,['#b98068','#c59078','#a9705c','#6f6d6e','#c9b9a8','#8d8a88'],'#7d6257'),plain=bricks==='cement'
  court(s,bricks,10,36,-92,mouth,.07,plain?0xb58570:0xffffff)
  court(s,bricks,10,t0-.2,mouth,-62.5,.07,plain?0xb58570:0xffffff);court(s,bricks,t1+.2,36,mouth,-62.5,.07,plain?0xb58570:0xffffff)
  for(const t of [15,16.6,26.4,28])court(s,'cement',t,t+.8,-92,mouth,.085,t===15||t===28?0x6b6d70:0xc9bda9)
  // Level at the mouth, then an arc down to the kerb at the far end.
  const top=(e:number)=>y+3.35-2.75*Math.max(0,(e-.18)/.82)**2.1,n=10,q=(e:number)=>mouth+long*e
  for(let i=0;i<n;i++){
    const e=i/n,g=(i+1)/n
    panel(s,'glass',[t0,q(e),top(e)],[t1,q(e),top(e)],[t1,q(g),top(g)],[t0,q(g),top(g)],green)
    panel(s,'glass',[t0,q(e),top(e)-.02],[t1,q(e),top(e)-.02],[t1,q(g),top(g)-.02],[t0,q(g),top(g)-.02],green)
    bar(s,[t0,q(e),top(e)-.06],[t1,q(e),top(e)-.06],.05,frame)
    for(const t of [t0,(t0+t1)/2,t1])bar(s,[t,q(e),top(e)],[t,q(g),top(g)],t===t0||t===t1?.11:.05,frame)
    for(const t of [t0,t1]){
      panel(s,'glass',[t,q(e),y+.5],[t,q(g),y+.5],[t,q(g),Math.max(y+.5,top(g))],[t,q(e),top(e)],green)
      if(top(e)>y+.7)mass(s,'paint',t,q(e),(y+.5+top(e))/2,.11,top(e)-y-.5,.13,frame)
      if(top(g)>y+1.9)bar(s,[t,q(e),y+1.75],[t,q(g),y+1.75],.035,frame)
    }
  }
  panel(s,'base',[t0-.5,mouth-.7,top(0)+.1],[t1+.5,mouth-.7,top(0)+.1],[t1+.5,mouth+.6,top(0)+.1],[t0-.5,mouth+.6,top(0)+.1],0xd5d7d4)
  mass(s,'base',(t0+t1)/2,mouth-.7,top(0),.1,.24,t1-t0+1,0xd5d7d4)
  for(const t of [t0,t1])mass(s,'granite',t,(mouth+foot)/2,y+.2,long,.62,.4,0xb1aca4)
  mass(s,'granite',(t0+t1)/2,foot,y+.2,.4,.62,t1-t0+.4,0xb1aca4)
  // Only the mouth shows. Treads grow darker towards the closed way below.
  mass(s,'rubber',(t0+t1)/2,mouth+long/2+1.2,y+.1,long-2.6,.05,t1-t0-.4,0x17191a)
  for(let i=0;i<9;i++)mass(s,'granite',(t0+t1)/2,mouth+.9+i*.34,y+.15-i*.004,.32,.05,t1-t0-.42,0x8f8d88-0x0e0e0e*i)
  for(const t of [t0+.4,(t0+t1)/2,t1-.4]){
    bar(s,[t,mouth+.5,y+1],[t,mouth+1.4,y+1],.03,0x3a3d3f);bar(s,[t,mouth+1.4,y+1],[t,mouth+3.6,y+.15],.03,0x3a3d3f)
    bar(s,[t,mouth+.5,y],[t,mouth+.5,y+1],.03,0x3a3d3f)
  }
  // Glazed lift in a grey frame.
  const c=28.4,r=-69,g=street(s,c,r),high=4.4
  mass(s,'glass',c,r,g+high/2,2.7,high,2.7,0x9fc0b8)
  for(const u of [-1.35,0,1.35])for(const v of [-1.35,1.35]){
    mass(s,'paint',c+u,r+v,g+high/2,.12,high,.12,frame);mass(s,'paint',c+v,r+u,g+high/2,.12,high,.12,frame)
  }
  for(const h of [1.1,2.2,3.3,high])mass(s,'paint',c,r,g+h,2.8,.1,2.8,frame)
  mass(s,'steel',c,r-1.38,g+1.08,.08,2.1,1.2,0xa9aeb0)
  // Two benches and a row of dark bicycle lockers under a slatted roof.
  for(const t of [12,14.4]){
    const h=street(s,t,-79)
    mass(s,'paint',t,-79,h+.45,.45,.06,1.7,0x3a2c22);mass(s,'paint',t,-78.76,h+.72,.05,.4,1.7,0x3a2c22)
    for(const o of [-.7,.7])mass(s,'paint',t+o,-79,h+.22,.42,.44,.06,0x26282a)
  }
  const l=street(s,33.6,-84)
  mass(s,'base',33.6,-84,l+1.12,9,2.24,1.9,0x4a4f57)
  for(let i=0;i<=9;i++)mass(s,'paint',33.6,-88.5+i,l+1.12,.03,2.24,1.93,0x33373d)
  mass(s,'paint',33.6,-84,l+1.12,9.02,.03,1.93,0x33373d)
  mass(s,'base',33.2,-84,l+2.62,9.8,.08,3.3,0xb98a66)
}
