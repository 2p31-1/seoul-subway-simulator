import {HALF} from '../geometry.ts'
import {crossBoard,rib,shell,skylight,stools,type Point,type Shed} from './arex-parts.ts'

// Gyeyang (A06). Broad columns clad in white panels, green-tinted windows
// above a low wall and a shallow arch over the whole station. Skylights
// follow the inner platform edges. Dimensions follow the 2025 photos.
const white=0xdedfdb
const rise=3.35
const radius=({aprons,gap}:Shed)=>Math.max(...aprons.map(p=>p.right))-gap/2+.3
export const gyeyangHeight=(s:Shed,x:number)=>s.f+3.72+rise*(1-((x-s.gap/2)/radius(s))**2)
export function gyeyangRoof(s:Shed){
  const {b,st,labels,a,z,f,gap}=s,c=gap/2,r=radius(s),spring=f+3.72
  const height=(x:number)=>gyeyangHeight(s,x)
  const n=16,points:Point[]=Array.from({length:n+1},(_,i)=>{
    const x=c-r+2*r*i/n
    return [x,height(x)]
  }),mid:Point=[c,-6]
  const open=(i:number)=>{
    const u=Math.abs((points[i][0]+points[i+1][0])/2-c),edge=st.edge+gap/2
    // One narrow row of skylights along either platform edge (photo 24696).
    return Math.abs(u-edge-.4)<r/n
  }
  shell(b,a,z,points,i=>open(i)?{light:true,outer:0,inner:0}:{outer:0xbfc3c4,inner:0x9b9e92},mid)
  for(let i=0;i<n;i++)if(open(i))skylight(b,a,z,points[i],points[i+1],Math.round((z-a)/4.3))
  for(let i=1;i<n;i++){
    const [x,y]=points[i]
    b.sweep('paint',a,z,[[x-.03,y-.06],[x-.03,y-.15],[x+.03,y-.15],[x+.03,y-.06]],0xc9cac4)
  }
  const bays=Math.round((z-a)/4.3),pitch=(z-a)/bays
  for(let i=0;i<=bays;i++){
    const d=a+i*pitch
    rib(b,d,points,mid,.2,.095,white)
    if(i%2)continue
    // A flatter lower chord crosses the tracks, tied to the arch.
    const lower=(x:number)=>spring+1.15+(rise-1.95)*(1-((x-c)/(r*.72))**2)
    const w=r*.72,m=8
    for(let j=0;j<m;j++){
      const x=c-w+2*w*j/m,q=c-w+2*w*(j+1)/m
      b.rod('paint',b.coord(d,x,Math.min(lower(x),height(x)-.2)),b.coord(d,q,Math.min(lower(q),height(q)-.2)),.065,white,.13)
      if(j)b.rod('paint',b.coord(d,x,lower(x)),b.coord(d,x,height(x)-.2),.035,white,.07)
    }
  }
  for(const {left,right,fence} of s.aprons){
    const k=fence,wall=k<0?left:right,m=(left+right)/2+k*.12
    const x=wall-k*.13,sill=f+.98,mid=f+2.02,head=f+3.1
    b.sweep('base',a,z,[[wall+k*.05,-1.3],[wall+k*.05,sill],[x-k*.05,sill],[x-k*.05,f]],0xd4d5d0)
    b.sweep('glass',a,z,[[wall,sill],[wall,head]],0x9fcfc4)
    b.sweep('base',a,z,[[wall+k*.05,head],[wall+k*.05,height(wall)],[x,height(wall)],[x,head],[wall+k*.05,head]],0xd4d5d0)
    for(const y of [sill,mid,head])b.sweep('paint',a,z,[[wall+k*.05,y-.035],[wall+k*.05,y+.035],[x,y+.035],[x,y-.035]],white)
    for(const y of [.82,1.1])b.sweep('steel',a,z,[[x-k*.1,f+y],[x-k*.1,f+y+.045],[x-k*.15,f+y+.045],[x-k*.15,f+y]],0xb9bfc1)
    const panes=Math.round((z-a)/1.44),pane=(z-a)/panes
    for(let i=0;i<=panes;i++)b.box('paint',a+i*pane,wall-k*.04,(sill+head)/2,.13,head-sill,i%3?.05:.12,white)
    const count=Math.round((z-a)/9.4),step=(z-a)/count
    for(let i=0;i<count;i++){
      const d=a+(i+.5)*step
      // Outer tubular post carrying the arch, clear of the windows.
      b.rod('paint',b.coord(d+step/2,x-k*.12,f),b.coord(d+step/2,x-k*.12,height(x)-.15),.1,white,.2)
      if(Math.abs(d-st.d)<9)continue
      const top=height(m)-.2,radius=.56
      b.pole('paint',d,m,(f+top)/2,radius,top-f,0xf0f0ec)
      b.pole('paint',d,m,f+.06,radius+.008,.12,0x2c2b2c)
      for(let y=f+.98;y<top;y+=.98)b.pole('paint',d,m,y,radius+.004,.014,0x8c908f)
      for(const [u,v] of [[1,0],[-1,0],[0,1],[0,-1]])b.box('steel',d+v*radius,m+u*radius,(f+top)/2,.014,top-f-.2,.014,0x8c908f)
      b.face('shadow',d,m,f+.03,3.4,3.4,0,0xffffff,-HALF)
      b.box('base',d,m-k*(radius+.012),f+1.66,.03,.78,.6,0x4a3f57)
      b.face(labels.pole,d,m-k*(radius+.03),f+1.66,.56,.75,-k*HALF)
      if(i%2===0)stools(b,d+step/2,wall-k*.55,f,6,0x926044)
      if(i%3===1)crossBoard(b,labels.platform,d+2.4,m,f+2.9,2.6,.52,height(m)-.25)
      if(i%3===2)crossBoard(b,i%2?labels.led:labels.exit,d+2.4,m,f+2.9,2.2,.5,height(m)-.25)
      b.box('lamp',d+step/2,m-k*.9,height(m-k*.9)-.42,.36,.07,1.25,0xf2f6f4)
    }
  }
}
