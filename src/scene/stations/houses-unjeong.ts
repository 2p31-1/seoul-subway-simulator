import {doors,drum} from './houses-plaza.ts'
import {glazed,joints,pale,white,type Labels,type Site} from './house-parts.ts'

// Fronts of the Gyeongui stations between Haengsin and Geumchon: Haengsin,
// Tanhyeon, Yadang, Unjeong, Geumneung and Geumchon. Forms follow the
// photographs in docs/seoul-station-survey.md. Widths, heights and depths are
// estimates read off doors and storeys.

const blue=0x2357a5,green=0x2f7f73,mullion=0xd9dfdd
type Point=[number,number,number]
// Glass band with upright bars.
function ribbon(s:Site,u:number,v:number,along:number,lo:number,hi:number,pitch:number,color=green){
  s.box('paint',u,v,(lo+hi)/2,along,.1,hi-lo,color)
  const n=Math.round(along/pitch)
  for(let i=0;i<=n;i++)s.box('steel',u-along/2+along*i/n,v+.08,(lo+hi)/2,.08,.08,hi-lo,mullion)
}
// Covered escalator that drops from `top` at u=a to the ground at u=b.
function chute(s:Site,a:number,b:number,v:number,deep:number,top:number,glass:number,roof:number){
  const high=3.6,lo=v-deep/2,hi=v+deep/2
  for(const q of [lo,hi]){
    s.quad(glass,[a,q,top],[b,q,-.3],[b,q,high-.6],[a,q,top+high])
    for(let i=0;i<=6;i++){
      const u=a+(b-a)*i/6,y=top*(1-i/6)
      s.rod([u,q,y-.2],[u,q,y+high-.6*i/6],.06,mullion)
    }
  }
  s.quad(roof,[a,lo-.3,top+high],[b,lo-.3,high-.6],[b,hi+.3,high-.6],[a,hi+.3,top+high])
  s.quad(roof,[a,lo,top],[b,lo,-.2],[b,hi,-.2],[a,hi,top])
}
function flight(s:Site,u:number,v:number,along:number,top:number,run:number){
  const n=Math.round(top/.32)
  for(let i=0;i<n;i++){
    const y=top*(1-i/n)
    s.box('base',u,v+run*(i+.5)/n,y/2-.4,along,run/n+.02,y+.8,i%2?0xaea48f:0xbdb39d)
  }
}

/** Unjeong: a white arched shell above broad steps, a thick hoop beside it. */
export function unjeong(s:Site,labels:Labels){
  const front=7,floor=6.6,half=19,crown=15.4,n=16
  const arc=(k:number):[number,number]=>{const t=2*k/n-1;return [half*t,floor+1.6+(crown-floor-1.6)*(1-t*t)]}
  for(const [o,along] of [[-1,30],[1,26]] as const){
    const u=o*(half+along/2-1)
    s.box('base',u,-1,floor+2.4,along,11,6,white)
    ribbon(s,u,front-2.44,along-1,floor+1.2,floor+3.7,1.9)
    s.box('base',u,-1,floor+5.5,along+.4,11.6,.3,pale)
    for(let i=0;i<4;i++)s.box('base',u+along*((i+.5)/4-.5),front-3.4,floor/2-.3,1,1,floor+1,0xc9ccca)
    s.box('base',u,-3.4,floor/2-.6,along,5,floor,0x767c7b)
  }
  for(let k=0;k<n;k++){
    const [u,y]=arc(k),[w,h]=arc(k+1)
    s.quad(k%2?0xe6e9e8:0xdde2e2,[u,-6,y],[w,-6,h],[w,front+3.6,h],[u,front+3.6,y])
    s.quad(0xc9cecd,[u,-6,y-.5],[w,-6,h-.5],[w,front+3.6,h-.5],[u,front+3.6,y-.5])
    s.quad(0xf0f2f1,[u,front+3.6,y-.5],[w,front+3.6,h-.5],[w,front+3.6,h],[u,front+3.6,y])
    // Glass behind the deep eaves.
    s.quad(0x4c8a7c,[u,front,floor],[w,front,floor],[w,front,h-.5],[u,front,y-.5])
    s.rod([u,front+.08,floor],[u,front+.08,y-.5],.05,mullion)
    s.rod([u,front+.2,y-.7],[u,front+3.5,y-.6],.06,0x8f9a92)
  }
  for(const y of [floor+3,floor+5.4])s.box('steel',0,front+.08,y,2*half*Math.sqrt(1-(y-floor-1)/(crown-floor)),.08,.09,mullion)
  // The hoop comes down to the ground on the left.
  const hoop:[number,number][]=[[-half-3.4,-.4],[-half-3.6,floor+3],[-half-1,floor+7],[-half+6,floor+9.4],[-3,crown+.5]]
  for(let i=1;i<hoop.length;i++){
    const [u,y]=hoop[i-1],[w,h]=hoop[i]
    s.quad(0xeff1f0,[u,-5,y],[u,front+2.4,y],[w,front+2.4,h],[w,-5,h])
    s.quad(0xd5d9d8,[u+1.6,front+2.4,y-.8],[u,front+2.4,y],[w,front+2.4,h],[w+1.2,front+2.4,h-1.6])
  }
  s.box('rubber',0,front+.1,floor+1.5,11,.12,3,0x26343a)
  s.box('paint',0,front+.9,floor+3.3,12,.14,.6,blue)
  s.box('base',0,front+2.6,floor/2-.4,30,5.6,floor+.8,0xb0a78f)
  flight(s,-4,front+5.4,15,floor,12.5)
  for(const u of [-11.7,3.7])s.quad(0xd6d2c4,[u,front+5.4,floor+1],[u,front+18,1],[u,front+18,-.5],[u,front+5.4,-.5])
  // Escalators under a sloping white roof beside the steps.
  const a=front+4,b=front+17
  for(const u of [4.6,10.4]){
    s.quad(0x9fc2b8,[u,a,floor],[u,b,-.2],[u,b,3.3],[u,a,floor+3.7])
    for(let i=0;i<=6;i++)s.rod([u,a+(b-a)*i/6,floor*(1-i/6)],[u,a+(b-a)*i/6,floor*(1-i/6)+3.5],.06,mullion)
  }
  s.quad(0xe9ecea,[4.2,a,floor+3.8],[4.2,b,3.4],[10.8,b,3.4],[10.8,a,floor+3.8])
  s.box('base',7.5,b+1.6,3.4,6.8,3.4,.4,white)
  s.box('paint',7.5,b+3.34,3.4,6.6,.08,.7,blue)
  for(const u of [4.6,10.4])s.box('base',u,b+2.9,1.5,.4,.4,3.8,white)
  if(labels.exterior)s.sign(labels.exterior,0,front+2.4,crown+1.35,13,2.6)
}

/** Yadang: a long white upper storey over open columns, stairs at one end. */
export function yadang(s:Site,labels:Labels){
  const front=6
  s.box('base',6,0,8.9,46,2*front,6.6,0xe4e8e8)
  joints(s,6,front+.02,46,5.6,12.2,1.1)
  s.box('base',-19.5,.8,8.2,7,2*front+1.6,5.4,0xdde2e3)
  ribbon(s,1,front+.05,22,7.7,10.5,1.6)
  ribbon(s,24,front+.05,9,7.7,10.8,1.5)
  s.box('base',24,0,12.6,10,2*front+.6,.8,white)
  // Deck roof over the platform side, on grey columns.
  s.box('base',4,front+1.6,5.4,50,4,.35,0x8b9292)
  ribbon(s,5,front-.4,34,4,5.2,2.2)
  for(let u=-17;u<=28;u+=5)s.box('base',u,front-.8,2.4,.9,.9,6,0x9ea4a4)
  s.box('base',4,-2,2.4,48,7,5.6,0x5d6769)
  for(let u=-18;u<30;u+=1.1)s.box('base',u,front+4.4,.7,.95,.12,1.4,u%2?0x8a6b45:0x967650)
  chute(s,-21,-33,front-1,6,5.6,0x79aea4,0xdfe5e6)
  s.box('base',-35,front-1,3.1,4,7.4,.4,white)
  s.box('paint',-35,front+2.76,3.1,3.9,.08,.6,blue)
  s.box('paint',-20.5,-3,7,3.6,3.6,14.6,0x3f8c8c)
  for(const u of [-22.3,-18.7])for(const v of [-4.8,-1.2])s.box('steel',u,v,7,.14,.14,14.6,mullion)
  for(const u of [-3,0,3])s.box('steel',u,front-.4,12.6,.08,.08,.9,0x7e8486)
  if(labels.exterior)s.sign(labels.exterior,0,front-.2,13.8,15,3)
}

/** Tanhyeon: grey angular volumes and slanting stairs above a stone wall. */
export function tanhyeon(s:Site,labels:Labels){
  const front=6,grey=0xb3b8ba
  s.box('base',2,-.4,8,26,2*front-.8,7.4,grey)
  joints(s,2,front-.38,26,4.6,11.4,1.1)
  s.box('base',2,-.4,1.8,26,2*front-3,5.2,0x6f7678)
  for(let i=0;i<4;i++)s.box('paint',-5+4.6*i,front-.36,9,3,.1,1.5,0x3d4f55)
  s.box('paint',-8,front-.36,8.4,1.2,.1,5,0x33464c)
  // Left block tapers towards its end under a leaning roof.
  s.quad(0xc3c8c9,[-11,front,4.6],[-31,front,5.8],[-31,front,9],[-11,front,11.7])
  s.quad(0x4a8078,[-12,front+.05,6.4],[-30,front+.05,6.9],[-30,front+.05,8.3],[-12,front+.05,9.2])
  for(let i=0;i<=11;i++)s.rod([-12-18*i/11,front+.1,6.4+.5*i/11],[-12-18*i/11,front+.1,9.2-.9*i/11],.05,mullion)
  s.quad(0xa4aaac,[-11,front+.4,11.8],[-32,front+.4,9.1],[-32,-front,9.1],[-11,-front,11.8])
  s.quad(0x868d8f,[-31,front,5.8],[-31,-front,5.8],[-31,-front,9],[-31,front,9])
  s.box('base',-21,-1,2.6,20,8,5.2,0x7d8486)
  // Pale tower beside the flight up to the footbridge.
  s.box('base',18.5,0,7,8,2*front,15,0xd6dadb)
  joints(s,18.5,front+.02,8,.8,14.2,1.2)
  for(const u of [16.6,19.4])s.box('paint',u,front+.04,11.4,1.3,.08,1.6,0x3d4f55)
  s.quad(0xd2d6d6,[15,front+2.6,10.4],[2,front+2.6,4.4],[2,front+2.6,5.6],[15,front+2.6,11.8])
  s.quad(0x9da4a5,[15,front,10.4],[2,front,4.4],[2,front+2.6,4.4],[15,front+2.6,10.4])
  s.quad(0xc6cbcc,[15,front,13.6],[2,front,7.6],[2,front+2.8,7.6],[15,front+2.8,13.6])
  for(let i=0;i<5;i++)s.rod([3+2.8*i,front+2.6,5.9+1.25*i],[3+2.8*i,front+2.6,8+1.25*i],.07,0x8f9698)
  // Turquoise lattice cube over the tower.
  for(let i=0;i<=4;i++)for(const v of [-5,1]){
    s.rod([14+4*i,v,13.8],[14+4*i,v,19.5],.08,0x86cfcf)
    if(i)s.rod([10+4*i,v,14+(i%2)*5.4],[14+4*i,v,19.4-(i%2)*5.4],.05,0x86cfcf)
  }
  for(const y of [14,16.7,19.5])for(const v of [-5,1])s.rod([14,v,y],[30,v,y],.07,0x86cfcf)
  for(let i=0;i<=4;i++)s.rod([14+4*i,-5,19.5],[14+4*i,1,19.5],.06,0x86cfcf)
  s.box('rubber',4,front+.3,1.6,7,.4,3.2,0x2f3a3d)
  s.box('paint',4,front+.9,3.6,8,.9,.6,blue)
  if(labels.exterior)s.sign(labels.exterior,18.5,front+.3,15,10,2)
}

/** Geumneung: leaning white struts either side of a raised glass hall. */
export function geumneung(s:Site,labels:Labels){
  const front=6,frame=0xd9dbd8
  s.box('base',0,-1,8.4,64,2*front-2,5.4,0xbfc4c3)
  ribbon(s,-4,front-.94,38,6.8,10.4,2.1,0x5d777b)
  s.box('base',0,-2,2.6,52,7,6.4,0x6e7675)
  s.box('base',22,front-1,9.6,20,1.6,4,0xb9bab4)
  // Roof with a raised beak on the left.
  s.quad(frame,[-34,front+1.6,13.4],[-10,front+1.6,11.6],[-10,-front,11.6],[-34,-front,13.4])
  s.quad(0xb8bcba,[-34,front+1.6,12.7],[-10,front+1.6,10.9],[-10,front+1.6,11.6],[-34,front+1.6,13.4])
  s.quad(0xb3b9b8,[-24,front,13.6],[-9,front,11.8],[-9,-3,14],[-24,-3,15.2])
  s.box('base',11,0,11.4,43,2*front+1,.5,frame)
  // Stair boxes run down outwards as broad diagonals.
  for(const [a,b] of [[-14,-36],[16,34]] as const){
    s.quad(frame,[a,front+3,9.6],[b,front+3,1.4],[b,front+3,-.3],[a,front+3,8])
    s.quad(0xa9aeac,[a,front,9.6],[b,front,1.4],[b,front+3,1.4],[a,front+3,9.6])
    s.quad(0x8b9190,[a,front,8],[b,front,-.3],[b,front+3,-.3],[a,front+3,8])
    s.quad(0x77918f,[a,front+2.9,9.6],[b,front+2.9,1.4],[b,front+2.9,4],[a,front+2.9,12])
    s.quad(frame,[a,front-.4,12.4],[b,front-.4,4.4],[b,front+3.4,4.4],[a,front+3.4,12.4])
  }
  for(const u of [-20,-7,7,20]){
    s.quad(frame,[u-1,front+.5,-.4],[u+.6,front+.5,-.4],[u+2.2,front+.5,6],[u,front+.5,6])
    s.box('base',u,front-1,2.8,1.3,1.3,6.4,0xc6c9c6)
  }
  s.box('rubber',0,front+.1,1.7,9,.12,3.4,0x2f3a3d)
  s.box('base',0,front+1.7,3.8,11,3.6,.35,frame)
  s.box('paint',0,front+3.54,3.8,9,.08,.6,blue)
  if(labels.exterior)s.sign(labels.exterior,4,front+.7,13.2,12.6,2.52)
}

/** Haengsin: stone blocks round a glazed corner drum, two signs on the roof. */
export function haengsin(site:Site,labels:Labels){
  // Written as seen from the square (#19026, #38550), with u to the right.
  // The tracks towards Jipyeong run to the left there.
  const s:Site={...site,
    at:(u,v,y)=>site.at(-u,v,y),
    box:(key,u,...rest)=>site.box(key,-u,...rest),
    quad:(color,...p)=>site.quad(color,...p.map(([u,v,y])=>[-u,v,y] as [number,number,number]).reverse()),
    rod:([u,v,y],[i,j,k],r,color)=>site.rod([-u,v,y],[-i,j,k],r,color),
    sign:(key,u,...rest)=>site.sign(key,-u,...rest)
  }
  const front=8,stone=0xd8cdbd
  s.box('base',4,0,6.6,34,2*front,14.6,stone)
  joints(s,4,front+.02,34,.4,13.6,1.1)
  s.box('base',4,0,13.95,34.6,2*front+.6,.4,0xe6dfd2)
  for(const [u,w,y,h] of [[-7,8,9.4,3],[4,4,10.4,1],[4,4,8.4,.8],[-7,7,3.6,2.4],[4,6,3.2,1.6]] as const)ribbon(s,u,front+.05,w,y-h/2,y+h/2,1.4,0x4f676a)
  // Glazed drum at the right corner, with an open ring above.
  const round=(r:number,lo:number,hi:number,color:number)=>drum(s,17,front-1.5,r,-Math.PI/2,Math.PI*.75,lo,hi,12,()=>color)
  round(4.2,-.4,3,stone);round(4,3,11.8,0x56787a);round(4.3,11.8,12.8,stone);round(4.6,14.4,15.2,0xe6dfd2)
  for(let i=0;i<7;i++){
    const t=-Math.PI/2+i*Math.PI*1.25/6,p:Point=[17+4.05*Math.sin(t),front-1.5+4.05*Math.cos(t),3]
    s.rod(p,[p[0],p[1],14.4],.08,mullion)
  }
  s.box('base',24,-2,6,7,11,13.4,0x7f8482)
  // Leaning glass hall and low entrance on the left.
  s.quad(0x6b8e8b,[-13,front-1,0],[-30,front-1,0],[-32,front-1,16.4],[-13,front-1,12.6])
  for(let i=0;i<=7;i++)s.rod([-13-2.45*i,front-.9,0],[-13-2.7*i,front-.9,12.6+.54*i],.09,0xe3e6e2)
  for(const y of [4,8,12])s.rod([-13,front-.88,y],[-31.4,front-.88,y+.5],.08,0xe3e6e2)
  s.quad(0xbec3c1,[-12,front+3,12.8],[-34,front+3,17.4],[-34,-front,17.4],[-12,-front,12.8])
  s.box('base',-21.5,-2,6,17,10,12,0xc9c3b6)
  s.box('base',-20,front+2.6,4.4,18,8,.9,0x9a8f80)
  for(const u of [-28,-20,-12])s.box('base',u,front+6,1.8,.9,.9,4.6,stone)
  s.box('rubber',-20,front-.8,1.9,13,.14,3.8,0x2e3a3d)
  s.box('paint',-20,front+6.64,4.4,9,.08,.62,blue)
  for(const [u,v] of [[-9,front-1],[9,front-1]] as const){
    s.box('paint',u,v,15.7,6.8,.5,2.4,0x2f6cb8)
    if(labels.exterior)s.sign(labels.exterior,u,v+.27,15.7,12.2,2.44)
  }
}

/** Geumchon: a white louvred hood against the viaduct over a wavy canopy. */
export function geumchon(s:Site,labels:Labels){
  const front=4,cover=0xdfe2e4
  // The hood leans back and narrows towards its top.
  const foot=8.4,top=20.6
  const u=(y:number)=>26-7*(y-foot)/(top-foot),v=(y:number)=>front+1.6-3.4*(y-foot)/(top-foot)
  const rows=9
  for(let i=0;i<rows;i++){
    const y=foot+(top-foot)*i/rows,h=foot+(top-foot)*(i+1)/rows
    s.quad(i%2?cover:0xd5d9dc,[-u(y),v(y),y],[u(y),v(y),y],[u(h),v(h),h],[-u(h),v(h),h])
    for(const o of [-1,1])s.quad(0xc6cbce,[o*u(y),v(y),y],[o*u(y),-front,y],[o*u(h),-front,h],[o*u(h),v(h),h])
  }
  for(let i=1;i<11;i++){
    const k=i/11*2-1
    s.rod([k*u(foot),v(foot)+.05,foot],[k*u(top),v(top)+.05,top],.05,0xaab0b4)
  }
  s.quad(0xb9bfc2,[-19,v(top),top],[19,v(top),top],[19,-front,top],[-19,-front,top])
  for(let i=0;i<=12;i++)s.rod([-18+3*i,v(top)+.2,top],[-18+3*i,v(top)-.6,top+1.3],.07,0xd4d8da)
  s.rod([-18,v(top)-.6,top+1.3],[18,v(top)-.6,top+1.3],.08,0xd4d8da)
  // Canopy that rises and falls four times along the front.
  const n=32,wave=(k:number)=>6.9+.75*Math.sin(k/n*8*Math.PI)
  for(let k=0;k<n;k++){
    const a=-28+56*k/n,b=-28+56*(k+1)/n,y=wave(k),h=wave(k+1)
    s.quad(0xb8bdc0,[a,front,y+.4],[b,front,h+.4],[b,front+3.6,h],[a,front+3.6,y])
    s.quad(0x8d9497,[a,front,y+.1],[b,front,h+.1],[b,front+3.6,h-.3],[a,front+3.6,y-.3])
    s.quad(0xe2e5e6,[a,front+3.6,y-.3],[b,front+3.6,h-.3],[b,front+3.6,h],[a,front+3.6,y])
  }
  s.box('base',0,0,7.9,54,2*front,1.2,0xc4c9cb)
  for(const k of [-24,-12,-3,8]){
    s.box('base',k,front-1.2,3.4,3,2.4,8,0xcfd3d4)
    s.box('base',k,front-1.2,-.1,3.1,2.5,.9,0x8b8f90)
  }
  glazed(s,16,front-.4,12.6,0,7.2,1.6,0x4b5e64)
  s.box('base',24,front-1.2,3.4,3.4,2.4,8,0xcfd3d4)
  doors(s,16,front-.2,7,2.8,4)
  s.box('paint',16,front+.1,3.2,9,.14,.6,blue)
  const y=14.4
  s.box('paint',0,v(y)+.4,y,9.6,.9,3.2,0x2f6cb8)
  if(labels.exterior)s.sign(labels.exterior,0,v(y)+.87,y,16.4,3.28)
}
