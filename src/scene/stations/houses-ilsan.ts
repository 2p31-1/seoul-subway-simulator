import {doors,drum} from './houses-plaza.ts'
import {glazed,joints,white,type Labels,type Site} from './house-parts.ts'

// Station buildings on the Gyeongui side beyond Haengsin: Neunggok, Goksan,
// Baengma, Pungsan, Ilsan and Munsan. Fronts follow the photographs
// in docs/seoul-station-survey.md. Widths and heights are read off doors, so
// they are estimates, as are the depths and the ends.

const blue=0x2357a5,window=0x4c6468,green=0x4f948b
type Point=[number,number,number]
// Rows of openings, each split into panes, on a wall facing the square.
function panes(s:Site,u:number,v:number,along:number,y:number,high:number,n:number,w:number,color=window){
  for(let i=0;i<n;i++){
    const x=u+along*((i+.5)/n-.5)
    s.box('paint',x,v,y,w,.1,high,color)
    for(let k=-1;k<=1;k+=2)s.box('steel',x+k*w/6,v+.07,y,.06,.06,high,0xd8dddc)
    s.box('steel',x,v+.07,y-high*.14,w,.06,.06,0xd8dddc)
  }
}
function steps(s:Site,u:number,v:number,along:number,floor:number){
  const n=Math.round(floor/.16)
  for(let i=0;i<n;i++){
    const y=floor-.16*i
    s.box('base',u,v+.34*(i+.5),y/2-.4,along,.36,y+.8,i%2?0xbdb8ac:0xcbc6ba)
  }
}

/** Neunggok: a five-storey white front, a glazed middle under a lens-shaped
 * name board, and a curved porch on slender posts. */
export function neunggok(s:Site,labels:Labels){
  const front=8,floor=.8
  for(const [o,along] of [[-1,34],[1,30]] as const){
    const u=o*(8+along/2)
    s.box('base',u,0,7.6,along,2*front-1.6,17,white)
    joints(s,u,front-.76,along,.4,16,1.6)
    for(const y of [2.4,5.9,9.1,12.1])panes(s,u,front-.74,along-1.4,y,1.7,9,1.75)
    s.box('base',u,.4,16.3,along+.6,2*front,.5,0x8d9294)
  }
  s.box('base',0,0,8.7,16.4,2*front,19.2,0xe3e6e6)
  glazed(s,-1.6,front+.04,11.4,5,14.2,1.4,0x8c8266)
  s.box('base',6,front-.4,9.4,2,1.6,19,white)
  // Leaning roof line that carries on over the left wing.
  s.quad(0x9aa0a2,[-20,front+1.2,16.6],[9,front+1.2,19.2],[9,-front,19.2],[-20,-front,16.6])
  s.quad(0x7d8386,[-20,front+1.2,16.1],[9,front+1.2,18.6],[9,front+1.2,19.2],[-20,front+1.2,16.6])
  // Name board, pointed at both ends.
  const n=10,lens=(k:number)=>1.35*Math.sqrt(Math.max(0,1-(2*k/n-1)**2))
  for(let k=0;k<n;k++){
    const u=-9.6+17*k/n,w=-9.6+17*(k+1)/n
    s.quad(0xeceeee,[u,front+1.1,15.2-lens(k)],[w,front+1.1,15.2-lens(k+1)],[w,front+1.1,15.2+lens(k+1)],[u,front+1.1,15.2+lens(k)])
    for(const o of [-1,1])s.quad(0x8c9294,[u,front+1.1,15.2+o*lens(k)],[w,front+1.1,15.2+o*lens(k+1)],[w,front-.2,15.2+o*lens(k+1)],[u,front-.2,15.2+o*lens(k)])
  }
  // Porch: its nose reaches out over the steps to the left.
  const m=10
  const rim=(k:number):Point=>{const t=Math.PI*k/m;return [-3-12*Math.cos(t),front+.3+9.4*Math.sin(t)*(1-.18*Math.cos(t)),5.6+1.3*Math.sin(t)+1.1*(1-Math.cos(t))]}
  // The right-hand end sweeps up (41493).
  const lift=(p:Point)=>1.1*(p[0]+15)/12
  for(let k=0;k<m;k++){
    const e=rim(k),f=rim(k+1),up=(p:Point,h:number):Point=>[p[0],p[1],p[2]+h]
    s.quad(0xa9aeb0,up(e,.62),up(f,.62),[f[0],front,6.9+lift(f)],[e[0],front,6.9+lift(e)])
    s.quad(0x99775a,e,f,[f[0],front,5.5+lift(f)],[e[0],front,5.5+lift(e)])
    s.quad(0xb9bec0,e,f,up(f,.62),up(e,.62))
  }
  for(const [u,v] of [[-12,front+5.2],[-3,front+8.4],[6,front+6]])s.rod([u,v,-.4],[u*.97,v-.5,6.1+lift([u,0,0])],.2,0xd9dbd8)
  s.box('base',-3,front+4,floor/2-.4,25,8,floor+.8,0xbab5a9)
  steps(s,-3,front+8,25,floor)
  s.box('rubber',-3,front+.1,2.9,12,.14,4.2,0x2c3437)
  for(const u of [-7,1])s.box('base',u,front+.4,2.9,.7,.7,4.4,0xc77f45)
  s.box('paint',-3,front+.5,4.5,11,.16,.6,blue)
  if(labels.exterior)s.sign(labels.exterior,-1.1,front+1.2,15.3,12,2.4)
}

/** Goksan: a stone block with a green glass upper floor and a round corner. */
export function goksan(s:Site,labels:Labels){
  const front=7,half=15,stone=0xc9bda5,cu=-half,cv=front-1
  s.box('base',0,0,5.6,2*half,2*front,12.8,stone)
  joints(s,1,front+.02,2*half-2,.2,5.6,.95)
  s.box('paint',0,front+.03,8.4,2*half-1.6,.1,5,green)
  for(const o of [-1,1]){
    s.box('paint',o*(half+.03),0,8.4,.1,2*front-1.4,5,green)
    for(let v=-front+.8;v<front;v+=1.5)s.box('steel',o*(half+.1),v,8.4,.08,.09,5,0xb8d0c4)
  }
  for(let i=0;i<=19;i++)s.box('steel',-half+.8+(2*half-1.6)*i/19,front+.1,8.4,.09,.1,5,0xb8d0c4)
  s.box('steel',0,front+.1,10,2*half-1.6,.08,.07,0xb8d0c4)
  s.box('paint',6,front+.04,3.6,2.6,.06,.5,0x4e5a58)
  s.box('base',9,-2,12.6,5,4,2.4,stone)
  // The round corner stands on one post and ends in an open ring.
  const wall=(lo:number,hi:number,color:number,r=3)=>drum(s,cu,cv,r,-Math.PI,Math.PI,lo,hi,16,()=>color)
  wall(4.6,6.6,0xbcb4a3);wall(6.6,8,0x3f6a63,2.8);wall(8,8.7,0xbcb4a3);wall(8.7,10.6,0x39474a,2.6);wall(10.6,12.2,0xbcb4a3)
  drum(s,cu,cv,3,-Math.PI,Math.PI,4.6,4.6,16,()=>0x8d8779,0)
  drum(s,cu,cv,3,-Math.PI,Math.PI,12.2,12.2,16,()=>0xc8c0af,1.9)
  s.rod([cu-.6,cv+.6,-.4],[cu-.6,cv+.6,4.7],.42,0xb3ab9b)
  doors(s,cu+4.4,front+.08,5,2.9,4)
  s.box('paint',cu+4.4,front+.6,3.3,6,1,.55,blue)
  for(let i=0;i<3;i++)s.rod([-3+1.7*i,front+6,0],[-3+1.7*i,front+6,9.4],.07,0xdadcdb)
  s.box('base',-1.3,front+6,.2,5.4,1.2,.5,0xb5b2a9)
  for(const u of [-7,-3.4,.2])s.box('steel',u,front-.6,12.6,.08,.08,1.6,0x7e8486)
  if(labels.exterior)s.sign(labels.exterior,-3.4,front-.4,13.6,12,2.4)
}

/** Baengma: a long, slightly bowed white front between green glass towers. */
export function baengma(s:Site,labels:Labels){
  const half=45,bow=(u:number)=>8-3.2*(u/half)**2,n=18
  for(let i=0;i<n;i++){
    const u=half*(2*i/n-1),w=half*(2*(i+1)/n-1),mid=(u+w)/2,v=bow(mid),along=w-u
    s.box('base',mid,v/2-3.5,6.1,along+.02,v+7,13.4,white)
    for(const [y,h] of [[2.3,3.2],[6.9,1.5],[10,1.4]] as const){
      s.box('paint',mid,v+.04,y,along-.9,.1,h,y<3?0x2f3d3f:0x5b7f7a)
      for(const k of [-.25,0,.25])s.box('steel',mid+k*(along-.9),v+.11,y,.07,.07,h,0xd9dedc)
      s.box('steel',mid,v+.11,y,along-.9,.07,.07,0xd9dedc)
    }
    for(const y of [4.5,5.5,8.4,11.4])s.box('base',mid,v+.03,y,along,.04,.04,0xadb3b2)
    s.box('base',mid,v+.12,12.5,along+.02,.5,.7,0xdfe2e1)
  }
  for(const u of [-38,-13,16,41]){
    const v=bow(u)+.7,high=u===16?17.4:16
    s.box('paint',u,v-1.6,high/2-.4,3.6,4.4,high+.8,green)
    for(const k of [-1.8,-.6,.6,1.8])s.box('steel',u+k,v+.64,high/2,.08,.08,high,0xaed2c9)
    for(let y=1.4;y<high;y+=1.35)s.box('steel',u,v+.64,y,3.6,.08,.07,0xaed2c9)
  }
  // Low bronze canopy along the doors, at the head of the steps.
  s.box('base',1,bow(0)+2,3.9,40,4,.26,0x6f5b4a)
  for(let u=-17;u<=19;u+=6)s.box('base',u,bow(0)+3.6,1.7,.24,.24,4.4,0x7d6a58)
  s.box('paint',1,bow(0)+4.04,3.9,7,.08,.5,blue)
  for(let i=0;i<5;i++)s.box('base',1,bow(0)+5+.5*i,.32-.1*i,64,.5,.2,i%2?0xa86a52:0xb5785f)
  for(const u of [-5,-1.6,1.6,5])s.box('steel',1.5+u,bow(0)-.4,13.4,.09,.09,1.4,0x7e8486)
  if(labels.exterior)s.sign(labels.exterior,1.5,bow(0)-.2,15,15.6,3.12)
}

/** Pungsan: an oval glass hall under a long bronze canopy that lifts at one
 * end and folds down into the pier with the name at the other. */
export function pungsan(s:Site,labels:Labels){
  const n=20,ring=(k:number,r:number,y:number):Point=>{
    const t=2*Math.PI*k/n
    return [-3+19*r*Math.sin(t),-1+7.5*r*Math.cos(t),y]
  }
  const wall=(r:number,lo:number,w:number,hi:number,color:(k:number)=>number)=>{
    for(let k=0;k<n;k++)s.quad(color(k),ring(k,r,lo),ring(k+1,r,lo),ring(k+1,w,hi),ring(k,w,hi))
  }
  const metal=0x857a70,under=0xa59a8e
  wall(1,-.6,1,6.6,k=>k%2?0x4e6c70:0x5b7b7f)
  wall(1.05,6.6,1.05,7.7,()=>0xb9b6ae)
  wall(1.05,7.7,0,8,()=>0xa9a7a0)
  for(let k=0;k<n;k++)s.rod(ring(k,1.005,0),ring(k,1.005,6.6),.06,0xd4dad8)
  for(const y of [2.3,4.5])for(let k=0;k<n;k++)s.rod(ring(k,1.005,y),ring(k+1,1.005,y),.045,0xd4dad8)
  // Heights of the blade from its raised tip to the pier.
  const blade=[[-27,12.6],[-20,9.9],[-13,8.1],[-5,6.9],[4,6.3],[13,6.1],[19,6.2]]
  for(let i=1;i<blade.length;i++){
    const [u,y]=blade[i-1],[w,h]=blade[i],a=9+(i-1)*.35,b=9+i*.35,t=i===1?.12:.8
    s.quad(metal,[u,a,y+t],[w,b,h+.8],[w,b+6.4,h+.8],[u,a+(i===1?1.2:6.4),y+t])
    s.quad(under,[u,a,y],[w,b,h],[w,b+6.4,h],[u,a+(i===1?1.2:6.4),y])
    s.quad(0x6f655c,[u,a+(i===1?1.2:6.4),y],[w,b+6.4,h],[w,b+6.4,h+.8],[u,a+(i===1?1.2:6.4),y+t])
    s.quad(0x6f655c,[u,a,y],[w,b,h],[w,b,h+.8],[u,a,y+t])
  }
  s.box('base',22,13,5.2,6,4.4,11.6,0x978c81)
  s.quad(metal,[19,11,11],[25,11,11],[4,5,9.2],[0,5,9.2])
  s.quad(under,[19,11,10.4],[25,11,10.4],[4,5,8.6],[0,5,8.6])
  for(const [u,k] of [[-12,-4],[-2,5],[8,-4],[15,4]])s.rod([u,13.4,-.4],[u+k,12.6,7],.3,0x8d8175)
  s.box('paint',2,14.9,5.7,7,.12,.6,blue)
  doors(s,2,7.2,8,3,6)
  for(let i=0;i<3;i++)s.rod([-10+2.6*i,20,0],[-10+2.6*i,20,9.6],.06,0xdadcdb)
  if(labels.exterior)s.sign(labels.exterior,22,15.3,12.9,11,2.2)
}

/** Ilsan: white wings on either side of a tall porch at the head of steps. */
export function ilsan(s:Site,labels:Labels){
  const front=7,floor=1.9,hood=0xa3a8ab
  for(const [u,along] of [[-19,20],[16,18]] as const){
    s.box('base',u,-.6,6.1,along,2*front-1.2,13.4,white)
    joints(s,u,front-1.16,along,.4,12.6,1.5)
    for(const y of [2.6,6.4,10.2])panes(s,u,front-1.14,along-2,y,1.5,y===10.2?6:4,1.6)
    s.box('base',u,-.6,12.7,along+.5,2*front-.8,.35,0xb5babb)
  }
  // Tower with the name, set back from the porch.
  s.box('base',-1,-.6,7.6,16,2*front,16.4,0xe6e8e7)
  glazed(s,-6.4,front+.44,2.6,3.6,13.4,1.3,0x7f9ea0)
  s.box('base',2,front+.8,13.6,9.6,2.4,.5,hood)
  for(const u of [-3.4,2,7.4])s.box('base',u,front+3.4,4.6,1.3,1.3,10,0xdedfdc)
  glazed(s,-.7,front+3.3,4,floor,8.6,1.3,0x7b9a96)
  // Hood splaying outward from the posts, then the glass awning below it.
  const eave:Point[]=[[-6.6,front+.4,11.4],[-6.6,front+7.6,11.4],[10.6,front+7.6,11.4],[10.6,front+.4,11.4]]
  const sill:Point[]=[[-4.4,front+.4,9.4],[-4.4,front+4.8,9.4],[8.4,front+4.8,9.4],[8.4,front+.4,9.4]]
  for(let i=1;i<4;i++)s.quad(i===2?0x8f9598:0x9ca2a4,sill[i-1],sill[i],eave[i],eave[i-1])
  s.quad(0xb7bcbd,eave[0],eave[1],eave[2],eave[3]);s.quad(0xc2c5c4,sill[0],sill[1],sill[2],sill[3])
  s.quad(0x86a59d,[2,front+4.2,6.6],[13,front+4.2,6.6],[13,front+8.6,6],[2,front+8.6,6])
  for(let u=2;u<=13;u+=1.8)s.rod([u,front+4.2,6.5],[u,front+8.6,5.9],.07,0xaeb6b4)
  for(const u of [3,12])s.rod([u,front+8,-.4],[u,front+8,6],.13,0xc9cccb)
  s.box('rubber',3.4,front+.44,floor+1.7,11,.12,3.4,0x2d383b)
  s.box('paint',4,front+1.1,floor+3.7,8.6,.14,.55,blue)
  s.box('base',2,front+4,floor/2-.4,22,8,floor+.8,0xc3beb2)
  steps(s,4,front+8,15,floor)
  s.box('base',-10,front+9,.7,10,4,2.2,0xa69c8c)
  for(let i=0;i<3;i++)s.rod([17+1.4*i,front+10,0],[17+1.4*i,front+10,10],.06,0xdadcdb)
  for(const u of [-5,-1,3])s.box('steel',u,front-.6,16.3,.08,.08,1.2,0x7e8486)
  if(labels.exterior)s.sign(labels.exterior,-1,front-.4,17.7,13,2.6)
}

/** Munsan: four white storeys and a corner tower under a dark red ring. */
export function munsan(s:Site,labels:Labels){
  const front=9
  s.box('base',13,-1,7.5,28,2*front-2,16.6,white)
  joints(s,13,front-.98,28,.4,15.4,1.5)
  for(const y of [2.6,6.2,9.8,13.2])panes(s,14,front-.96,25,y,1.7,4,4.6,0x33504e)
  s.box('base',13,-1,15.9,28.4,2*front-1.6,.4,0xd2d5d4)
  s.box('base',-19,-1,6,20,2*front-2,13.6,white)
  joints(s,-19,front-.98,20,.4,12.4,1.5)
  for(const y of [2.6,6.4])panes(s,-19,front-.96,18,y,1.3,4,2.2,0x33504e)
  // Glass that thins out along the falling eaves.
  s.quad(green,[-28.5,front-.9,7.6],[-9,front-.9,9.6],[-9,front-.9,12],[-28.5,front-.9,12])
  for(let u=-28;u<-9;u+=2.2)s.rod([u,front-.84,7.7+(u+28.5)/9.8],[u,front-.84,12],.05,0xc7dad4)
  // Corner tower.
  s.box('base',-5,0,9.6,9,2*front,20.8,0xeceeec)
  joints(s,-5,front+.02,9,.4,19.6,1.5)
  glazed(s,-5,front+.05,3.4,3.6,14.4,1.15,0x3f706a)
  const red=0x7c2c2a,cu=-5,cv=2
  drum(s,cu,cv,4.4,-Math.PI,Math.PI,22.4,23.3,18,()=>red,4.8)
  drum(s,cu,cv,4.4,-Math.PI,Math.PI,22.4,22.4,18,()=>0x632220,0)
  drum(s,cu,cv,4.8,-Math.PI,Math.PI,23.3,23.3,18,()=>0x8c3a36,2.4)
  drum(s,cu,cv,3.4,-Math.PI,Math.PI,20,22.4,18,k=>k%2?0x4c2422:0x6e2a28)
  s.box('rubber',-4,front+.1,1.7,7,.12,3.4,0x2f3d3f)
  s.box('paint',-4,front+.7,3.7,8,1.2,.5,blue)
  if(labels.exterior)s.sign(labels.exterior,-5,front+.3,17.4,11,2.2)
}
