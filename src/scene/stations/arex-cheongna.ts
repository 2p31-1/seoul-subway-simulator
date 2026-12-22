import type {Apron} from '../openStation.ts'
import {beam,crossBoard,nameBoard,post,type Shed} from './arex-parts.ts'

// Cheongna International City (A071), opened 2014. A flat deck runs between
// two rows of pale blue columns. The wings rise outwards and leave daylight
// above the white wall with paired louvres. Dimensions follow the photos.
const deck=4.72,wing=6.05
export function cheongnaRoof(s:Shed,{left,right}:Apron,hole:[number,number]){
  const {b,st,labels,a,z,f}=s,m=(left+right)/2,row=2.42
  const parts=([[a,hole[0]],[hole[1],z]] as [number,number][]).filter(([u,v])=>v>u)
  for(const [u,v] of parts){
    b.sweep('base',u,v,[[m+row,f+deck],[m-row,f+deck]],0x74787a)
    b.sweep('base',u,v,[[m-row,f+deck+.3],[m+row,f+deck+.3]],0x9ea4a7)
    for(let j=-2;j<=2;j++){
      const x=m+j*.82
      b.sweep('paint',u,v,[[x-.04,f+deck],[x-.04,f+deck-.11],[x+.04,f+deck-.11],[x+.04,f+deck]],0xa7adb0)
    }
  }
  for(const k of [-1,1]){
    const wall=(k<0?left:right)-k*.18,out=wall+k*.115,inn=wall-k*.115,x=m+k*row
    const low=f+2.95,head=f+4.93,tip=(k<0?left:right)+k*.95
    b.sweep('base',a,z,[[out,low],[out,head],[inn,head],[inn,low],[out,low]],0xe2e4e3)
    for(const y of [low+.5,head-.04])b.sweep('steel',a,z,[[inn-k*.006,y],[inn-k*.006,y+.018]],0x979c9d)
    b.sweep('base',a,z,[[tip,f+wing],[x,f+deck+.14]],0xc5c8c7)
    b.sweep('base',a,z,[[x,f+deck+.3],[tip,f+wing+.16],[tip,f+wing-.05]],0xa9adae)
    b.sweep('paint',a,z,[[x-.08,f+deck+.12],[x-.08,f+deck-.2],[x+.08,f+deck-.2],[x+.08,f+deck+.12]],0xaab4b9)
    b.sweep('lamp',a,z,[[x-k*.5-.05,f+deck-.14],[x-k*.5+.05,f+deck-.14]],0xe6eef4)
    // Two louvres and then a plain panel, repeated along the platform.
    const n=Math.round((z-a)/4.1),pitch=(z-a)/n
    for(let i=0;i<n;i++){
      const d=a+(i+.5)*pitch
      for(const o of [-1,1]){
        const at=d+o*.86,y=f+4.12
        b.box('base',at,wall,y,.25,1.18,1.18,0x6f6a68)
        for(let j=0;j<6;j++)b.box('base',at,wall,y-.48+j*.19,.285,.085,1.1,0x9b9591)
      }
      b.box('steel',d+pitch/2,inn,(low+head)/2,.014,head-low,.02,0x979c9d)
    }
  }
  const n=Math.round((z-a)/8.1),pitch=(z-a)/n
  for(let i=0;i<=n*2;i++){
    const d=a+i*pitch/2,major=i%2===1,open=d>hole[0]&&d<hole[1]
    if(!open)b.box('paint',d,m,f+deck-.12,row*2,major?.3:.17,major?.22:.12,0xa3adb2)
    for(const k of [-1,1]){
      const x=m+k*row,tip=(k<0?left:right)+k*.8
      beam(b,'paint',d,x,f+deck-.02,tip,f+wing-.1,major?.24:.14,major?.17:.1,0xb9c0c3)
      if(!major)continue
      post(b,d,x,f,f+deck-.1,.18,0xb9c9d3,0xa5adb1,.05)
      const t=.62
      beam(b,'paint',d,x,f+deck-.95,x+(tip-x)*t,f+deck+(wing-deck)*t-.14,.13,.12,0xb9c0c3)
      if(i%4===1){
        b.pole('chrome',d+.27,x,f+deck/2+.12,.055,deck-.34,0xc3c8ca)
        b.rod('chrome',b.coord(d+.27,x,f+.3),b.coord(d+.52,x,f+.05),.055,0xc3c8ca)
      }
      b.face(labels.pole,d-.2,x,f+1.62,.32,.43,0)
      b.face(labels.pole,d+.2,x,f+1.62,.32,.43,Math.PI)
    }
    if(!major||open)continue
    const at=(i-1)/2
    if(at%3===1)nameBoard(b,labels,st,d+pitch/2,m,f+2.95,f+deck)
    if(at%3===2)for(const o of [-1,1])crossBoard(b,o===st.side?labels.platform:labels.led,d+1.2,m+o*1.7,f+2.86,2.1,.42,f+deck)
    if(at%4===0)for(const o of [-1,1])b.box('steel',d+pitch/2+o*.02,m,f+.72,.62,1.44,.28,0xb8bdbf)
  }
}
