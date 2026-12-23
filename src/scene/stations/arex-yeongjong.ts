import type {Apron} from '../openStation.ts'
import {beam,crossBoard,lamps,nameBoard,post,type Shed} from './arex-parts.ts'

// Yeongjong (A072), opened 2016. Two islands stand under separate roofs that
// fall to a gutter along the column line. Above the screen doors a solid
// wall with louvred openings is grey inside and sea green outside.
// Heights and bay lengths are estimated from the platform photographs.
const green=0x83aaa7,frame=0x8d9b9f,inside=0xd3d5d5
export const wallHead=5.15
const eaves=5,valley=4.28

export function yeongjongRoof(s:Shed,{left,right}:Apron,hole:[number,number]){
  const {b,st,labels,a,z,f}=s,m=(left+right)/2
  for(const k of [-1,1]){
    const wall=(k<0?left:right)-k*.18,out=wall+k*.115,inn=wall-k*.115
    const low=f+2.95,head=f+wallHead+.42
    b.sweep('base',a,z,[[inn,f+eaves+.1],[inn,low],[out,low]],inside)
    b.sweep('base',a,z,[[out,low],[out,head],[inn,head],[inn,f+eaves]],green)
    b.sweep('steel',a,z,[[out+k*.03,head-.02],[out+k*.03,head+.05],[inn-k*.03,head+.05]],0xb9c2c3)
    for(const y of [.62,2.06])b.sweep('base',a,z,[[out+k*.006,low+y],[out+k*.006,low+y+.022]],0xc4d8d5)
    const n=Math.round((z-a)/3.34),pitch=(z-a)/n
    for(let i=0;i<n;i++){
      const d=a+(i+.5)*pitch,y=f+4.32
      b.box('base',d,wall,y,.25,1.34,1.84,0x55827f)
      for(let j=0;j<6;j++)b.box('base',d,wall,y-.55+j*.22,.285,.1,1.76,0x93bdb8)
      b.box('base',d+pitch/2,out,(low+head)/2,.014,head-low,.022,0xc4d8d5)
    }
    // Deck, standing seams and purlins of one half of the roof.
    const parts:[number,number][]=[[a,hole[0]],[hole[1],z]]
    for(const [u,v] of parts){
      if(u>=v)continue
      b.sweep('base',u,v,[[inn,f+eaves+.2],[m,f+valley+.2]],0x6b7074)
      b.sweep('base',u,v,[[m,f+valley+.12],[inn,f+eaves+.12]],0xc6c1b8)
      for(let j=1;j<5;j++){
        const t=j/4.6,x=m+(inn-m)*t,y=f+valley+(eaves-valley)*t+.1
        b.sweep('paint',u,v,[[x-.05,y],[x-.05,y-.13],[x+.05,y-.13],[x+.05,y]],0xa9b2b4)
      }
      const c=Math.ceil((v-u)/.92)
      for(let j=0;j<=c;j++)beam(b,'steel',u+(v-u)*j/c,m,f+valley+.23,inn,f+eaves+.23,.05,.05,0x868b8f)
    }
  }
  b.sweep('steel',a,hole[0],[[m-.3,f+valley+.27],[m-.16,f+valley+.2],[m+.16,f+valley+.2],[m+.3,f+valley+.27]],0x4d5255)
  b.sweep('steel',hole[1],z,[[m-.3,f+valley+.27],[m-.16,f+valley+.2],[m+.16,f+valley+.2],[m+.3,f+valley+.27]],0x4d5255)
  const n=Math.round((z-a)/8.1),pitch=(z-a)/n
  for(let i=0;i<=2*n;i++){
    const d=a+i*pitch/2,major=i%2===1
    if(d>hole[0]&&d<hole[1])continue
    for(const x of [left+.3,right-.3])beam(b,'paint',d,m,f+valley-.1,x,f+eaves-.1,major?.34:.2,major?.24:.13,frame)
    if(!major)continue
    post(b,d,m,f,f+valley-.05,.19,0xb7c2c8,0x9da5a8,.06)
    b.box('paint',d,m,f+valley-.24,.52,.3,.52,frame)
    lamps(b,d+.42,m,f+3.42,.78)
    const k=(i-1)/2
    if(k%2)b.pole('paint',d+.3,m,f+valley/2,.06,valley-.1,0xc9ced0)
    if(k%3===1)nameBoard(b,labels,st,d+pitch/2,m,f+2.98,f+valley)
    else if(k%3===2)for(const o of [-1,1])crossBoard(b,o===st.side?labels.platform:labels.led,d+1.4,m+o*1.95,f+2.86,2.1,.42,f+valley+.2)
    for(const o of [-1,1])b.face(labels.pole,d,m+o*.2,f+1.62,.32,.43,o*Math.PI/2)
  }
  b.sweep('paint',a,hole[0],[[m-.09,f+valley+.05],[m-.09,f+valley-.28],[m+.09,f+valley-.28],[m+.09,f+valley+.05]],frame)
  b.sweep('paint',hole[1],z,[[m-.09,f+valley+.05],[m-.09,f+valley-.28],[m+.09,f+valley-.28],[m+.09,f+valley+.05]],frame)
}
