import {glazed,joints,pale,white,type Labels,type Site} from './house-parts.ts'

// Station buildings of the Gyeongui-Jungang Line between Munsan and Yangpyeong,
// and Maseok on the Gyeongchun Line. Fronts follow the photographs in
// docs/seoul-station-survey.md. Depths and the ends are estimates.

const blue=0x2357a5
/** Part of a drum. Angles run from the forecourt axis towards +u. */
function curve(s:Site,cu:number,cv:number,from:number,to:number,n:number,color:(k:number)=>number,
  r:number,lo:number,w=r,hi=lo){
  const p=(k:number,q:number,y:number):[number,number,number]=>{
    const t=from+(to-from)*k/n
    return [cu+q*Math.sin(t),cv+q*Math.cos(t),y]
  }
  for(let k=0;k<n;k++)s.quad(color(k),p(k,r,lo),p(k+1,r,lo),p(k+1,w,hi),p(k,w,hi))
}
/** Vertical joints of square metal panels. */
function seams(s:Site,u:number,v:number,along:number,lo:number,hi:number,pitch:number){
  const n=Math.round(along/pitch)
  for(let i=1;i<n;i++)s.box('base',u-along/2+along*i/n,v,(lo+hi)/2,.035,.03,hi-lo,0xa9adad)
}

/** Wollong: pale blue panels, with a curved porch beside the two-storey block. */
export function wollong(s:Site,labels:Labels){
  const panel=0xc3cddb,cu=-5,cv=-4,a=-Math.PI*.62,z=Math.PI*.42
  s.box('base',7,-5.5,3.3,24,15,7.8,panel)
  s.box('base',7,-5.5,7.3,24.2,15.2,.22,0xaab3bf)
  for(const v of [2.02,-13.02]){
    joints(s,7,v,24,.2,7.1,1.05);seams(s,7,v,24,-.4,7.1,1.5)
    for(const [u,y] of [[1.5,1.7],[6,1.7],[12.4,1.7],[16.4,1.7],[4,5],[9.8,5],[15.4,5]]){
      s.box('paint',u,v,y,1.3,.08,1.4,0x39444c)
      for(let i=-2;i<=2;i++)s.box('steel',u+.24*i,v+Math.sign(v)*.08,y,.035,.05,1.5,0x23292d)
    }
  }
  // Drum behind the visor, then the visor and its dark entrance.
  curve(s,cu,cv,a,z,18,()=>panel,8.6,-.6,8.6,6)
  curve(s,cu,cv,a,z,18,()=>0xa8aeb4,0,6,8.6,6)
  for(const y of [4.9,5.5])curve(s,cu,cv,a,z,18,()=>0xa9adad,8.63,y,8.63,y+.035)
  curve(s,cu,cv,a,z,18,k=>k%3?0x2a3439:0x64747b,8.7,-.1,8.7,2.95)
  curve(s,cu,cv,a,z,18,()=>0xced6e2,12,3,12.1,4.5)
  curve(s,cu,cv,a,z,18,()=>0xb9c0ca,8.6,4.62,12.1,4.5)
  curve(s,cu,cv,a,z,18,()=>0x7f868c,8.6,3.05,12,3)
  for(const t of [-1.5,-.8,-.1,.6])s.box('base',cu+10.8*Math.sin(t),cv+10.8*Math.cos(t),1.2,.75,.75,3.7,0xd5dbe4)
  s.box('paint',cu+1,cv+11.2,2.7,5.4,.12,.62,blue)
  if(labels.exterior){
    s.sign(labels.exterior,13,2.2,5.9,8,1.6)
    // The panel read from passing trains.
    s.box('base',2,-13.16,5.6,5.6,.24,2.1,0x8f989f)
    s.sign(labels.exterior,2,-13.32,5.7,8,1.6,true)
  }
}

/** Sinwon: a long stone wall under two flat roofs, with a balcony sign. */
export function sinwon(s:Site,labels:Labels){
  const stone=0xcfccc4,front=6.4,half=26
  s.box('base',0,0,3.3,2*half,12.8,7.8,stone)
  for(const o of [-1,1]){
    joints(s,o*15.5,front+.02,21,.2,7,1.2);seams(s,o*15.5,front+.02,21,-.4,7.1,1.8)
    s.box('base',o*16.5,.6,7.75,19.8,15.6,.28,0x8b8780)
    s.box('paint',o*16.5,.4,7.4,18,11.6,.5,0x59625f)
    s.box('paint',o*11.6,front+.04,2.35,9.4,.08,2,0xe8ece9)
    for(let i=0;i<8;i++)for(const [y,h] of [[2.95,.62],[2.3,.42],[1.7,.52]])
      s.box('paint',o*11.6-4.06+1.16*i,front+.1,y,.98,.06,h,y===2.3?0xbfc9c6:0x4d6a68)
  }
  s.box('base',0,.8,8.5,14.4,16,.32,0x8b8780)
  s.box('paint',0,.4,8,12.8,11.8,.7,0x59625f)
  // Balcony with the blue strip, and the slatted name frame above it.
  s.box('base',0,front+1.1,4.75,11.4,2.4,.32,0xb9b7b1)
  s.box('base',0,front+2.2,5.2,11.4,.2,.95,0xd9d8d3)
  s.box('paint',0,front+2.34,5.3,10,.1,.72,blue)
  for(let i=0;i<9;i++)s.box('steel',0,front+1.9,6+.24*i,7.6,.05,.1,0xf1f2f0)
  s.box('rubber',0,front+.05,1.4,8.2,.1,3,0x1f2729)
  s.box('paint',0,front+.14,2.66,8,.1,.5,blue)
  for(const u of [-4.1,-1.6,1.1,4.1])s.box('steel',u,front+.13,1.3,.1,.12,2.8,0x9aa19f)
  // Hand rails of the ramp.
  for(const y of [.45,.95])s.rod([-13,front+3.6,y],[13,front+3.6,y-.1],.035,0xc9ccca)
  for(let u=-13;u<=13;u+=2.6)s.rod([u,front+3.6,-.3],[u,front+3.6,.95],.035,0xc9ccca)
  if(labels.exterior)s.sign(labels.exterior,0,front+2,7.05,8.6,1.72)
}

/** Guksu: a brown slatted panel in a white gate, between mint glass wings. */
export function guksu(s:Site,labels:Labels){
  const stone=0xd6d4cd,front=8,mint=0xa7cfca
  for(const o of [-1,1]){
    s.box('base',o*19.5,-.6,3.1,23,15.2,7.4,white)
    joints(s,o*19.5,front-.98,23,.2,3.4,1.1)
    glazed(s,o*19.5,front-.94,22.4,3.5,6.5,1.5,mint)
    s.box('paint',o*19.5,front-.94,1.4,18,.1,.9,0x9fb6b6)
    for(let i=0;i<=12;i++)s.box('steel',o*19.5-9+1.5*i,front-.86,1.4,.07,.08,.9,0xeef1f0)
    s.box('base',o*19.5,-.6,6.95,23.4,15.8,.32,0xe3e4e1)
    s.rod([o*8.2,front-1.2,7.75],[o*31,front-1.2,7.75],.03,0xc9cdcc)
    for(let u=8.6;u<31;u+=2.4)s.rod([o*u,front-1.2,7.1],[o*u,front-1.2,7.75],.03,0xc9cdcc)
    s.box('base',o*7.1,.1,4.1,1.5,15.9,9.4,stone)
  }
  s.box('base',0,-.3,4.2,12.8,15,9.6,stone)
  s.box('paint',0,front-.72,6.3,12.7,.2,5,0x8b513b)
  s.box('paint',0,-7.86,6.3,12.7,.2,4.4,0x8b513b)
  for(let y=4.2;y<8.7;y+=.36)s.box('paint',0,front-.6,y,12.7,.08,.07,0x6e3c2c)
  for(const u of [-3,0,3])s.box('steel',u,front-.5,6.4,.1,.12,4.8,0xdfe2e0)
  s.box('base',0,.6,9.1,17.6,18.6,.75,0xe9eae8)
  // Rounded canopy over two pairs of doors.
  s.box('base',0,front+1,3.7,19,4,.34,0xe9eae8)
  s.rod([-9.5,front+3,3.7],[9.5,front+3,3.7],.24,0xf0f1ef)
  s.box('paint',0,front-.2,4.4,8.6,.2,.6,blue)
  s.box('rubber',0,front-.5,1.4,11.6,.2,2.9,0x212c30)
  for(let i=0;i<=6;i++)s.box('steel',-5.8+11.6*i/6,front-.36,1.4,.09,.12,2.9,0xb9bfbe)
  for(const o of [-1,1])s.box('paint',o*2.9,front-.3,2.6,4.6,.1,.42,blue)
  // Dull wall, small windows and a wavy eave on the side of the tracks.
  joints(s,0,-8.22,62,.2,6.6,1.2)
  for(let u=-28;u<=28;u+=4.5)if(Math.abs(u)>7.5)s.box('paint',u,-8.24,2.5,.9,.08,1.9,0x3f8079)
  const wave=(u:number)=>7.6+.7*Math.sin(u/3.2)
  for(let u=8;u<30;u+=1.6)s.quad(0xd4d8da,[u,-8.5,wave(u)-.6],[u+1.6,-8.5,wave(u+1.6)-.6],[u+1.6,-8.5,wave(u+1.6)],[u,-8.5,wave(u)])
  if(labels.exterior){
    s.sign(labels.exterior,0,front-.4,6.9,8.6,1.72)
    s.sign(labels.exterior,0,-8.3,6.4,6.6,1.32,true)
  }
}

/** Asin: blue glass and grey panels carried over an open ground floor. */
export function asin(s:Site,labels:Labels){
  const half=27,front=6.6,panel=0xc6c8ca
  s.box('base',-3,-2.6,2,43,7.6,5.2,0xa39c96)
  joints(s,-3,1.22,43,.2,4.4,.9)
  s.box('base',0,0,5.6,2*half,2*front,2,panel)
  s.box('base',0,0,4.55,2*half-.2,2*front-.2,.12,0x8d9092)
  joints(s,0,front+.02,2*half,4.6,6.6,1);seams(s,0,front+.02,2*half,4.6,6.6,1.1)
  // The glass leans outwards.
  for(const o of [-1,1]){
    const v=o*front,w=o*(front+.7)
    s.quad(0x2f82a8,[-half,v,6.6],[half,v,6.6],[half+.3,w,10.7],[-half-.3,w,10.7])
    for(let i=0;i<=40;i++)s.rod([(half)*(i/20-1),v+o*.04,6.6],[(half+.3)*(i/20-1),w+o*.04,10.7],.035,0x1d5573)
    for(const t of [.33,.66])s.rod([-half,v+o*(.7*t+.04),6.6+4.1*t],[half,v+o*(.7*t+.04),6.6+4.1*t],.03,0x1d5573)
    for(const u of [-15,-12.6,-3,4.8,11])s.box('paint',u,v+o*.42,8.3,1.1,.1,1.5,0x1b3f57)
    s.quad(0x2b789c,[o*half,-front,6.6],[o*half,front,6.6],[o*(half+.3),front+.7,10.7],[o*(half+.3),-front-.7,10.7])
  }
  s.box('base',0,0,10.85,2*half+1,2*front+1.9,.3,0x3b4247)
  for(let u=-half+1.6;u<half;u+=7.3)for(const v of [front-.8,-front+.8]){
    s.rod([u,v,-.8],[u,v,4.6],.42,0xb7babd)
  }
  s.box('paint',14.5,front-2.6,3.9,7.4,.14,.62,blue)
  s.box('glass',12,1.3,1.7,9,.1,3.4,0x33474c)
  for(const u of [-20,-11,-2])s.box('paint',u,1.25,1.2,1.9,.08,2.5,u===-11?0x2b3032:0xc5c6c4)
  // Yellow slatted screen at one end.
  for(let i=0;i<9;i++)s.box('paint',half-2.6,front+.3,.6+.46*i,5.6,.3,.08,0xc9b767)
  for(const u of [half-5.2,half-.2])s.box('paint',u,front+.3,2.2,.12,.3,4.6,0xc9b767)
  for(let i=0;i<8;i++)s.box('steel',-1,front-2,11.4+.3*i,8.4,.04,.04,0x5c666c)
  for(const u of [-5,-2.4,.4,3])s.rod([u,front-2,11],[u,front-2,13.7],.05,0x5c666c)
  if(labels.exterior)s.sign(labels.exterior,-1,front-1.94,12.6,9,1.8)
}

/** Obin: a brown glass box between low beige wings. */
export function obin(s:Site,labels:Labels){
  const front=6.4,brown=0x5a4038
  for(const o of [-1,1]){
    s.box('base',o*14.4,-1.4,1.9,16.4,12.4,5,0xb8aea0)
    s.box('base',o*14.4,-1.2,4.5,16.8,13.2,.24,0xcfcac0)
    for(let u=6.8;u<22.4;u+=.5)s.box('base',o*u,4.84,1.9,.08,.06,4.8,0xa1968a)
    for(const u of [9.2,14.4,19.6])glazed(s,o*u,4.9,2.6,.7,3.6,1.3,0x6b8f96)
  }
  s.box('paint',0,-.6,4,13,14,9.2,brown)
  for(const v of [front+.02,-7.62]){
    s.box('paint',0,v,6.2,12.2,.1,3.6,0x7d8078)
    s.box('paint',0,v,3.9,12.2,.1,.9,0x3f2b27)
    for(let i=0;i<=12;i++)s.box('steel',-6.1+12.2*i/12,v+Math.sign(v)*.08,5.6,.07,.1,4.6,0x8a7468)
  }
  // Clusters of light fins at both corners and right of the centre.
  for(const u of [-6.2,-5.8,-5.4,2.5,2.9,3.3,5.4,5.8,6.2])s.box('base',u,front+.24,4.2,.13,.34,8.4,0xc6a78e)
  s.box('base',0,-.6,8.8,14.6,16,.75,0xc3b6a7)
  s.box('base',0,-.6,8.35,13.8,15.2,.2,0x8c7d71)
  s.box('glass',0,front+1.4,3.7,13,2.6,.08,0xa9c0c4)
  for(let i=0;i<=6;i++)s.box('base',-6+2*i,front+1.3,3.55,.12,2.7,.2,0xdad7d1)
  s.box('paint',0,front+2.7,3.4,12.4,.12,.62,blue)
  s.box('paint',.8,front+1.3,2.75,7.6,.1,.5,blue)
  s.box('rubber',.8,front+.08,1.25,7.6,.12,2.6,0x242b2e)
  for(const u of [-3,-1.1,.8,2.7,4.6])s.box('steel',u,front+.18,1.25,.09,.1,2.6,0xb5b9b8)
  for(let i=0;i<8;i++)s.box('steel',0,front-1.2,9.4+.28*i,8.4,.04,.05,0xe3e6e4)
  for(const u of [-4,-1.4,1.4,4])s.rod([u,front-1.2,9.1],[u,front-1.2,11.5],.04,0xd5d9d7)
  if(labels.exterior)s.sign(labels.exterior,0,front-1.12,10.4,9,1.8)
}

/** Maseok: a glass drum with a louvred crown between two panelled wings. */
export function maseok(s:Site,labels:Labels){
  const front=9,cu=7,cv=6,r=8.4,n=28,all=[-Math.PI*.64,Math.PI*.64] as const
  for(const [u,along,high] of [[-23,44,10.2],[31,33,7.6]] as const){
    s.box('base',u,-2.5,high/2-.4,along,23,high+.8,pale)
    joints(s,u,front+.02,along,.2,high,1.05);seams(s,u,front+.02,along,-.4,high,2.1)
    s.box('base',u,-2.5,high+.12,along+.6,23.6,.3,0xaeb3b5)
    s.box('paint',u,front+.03,1.9,along-5,.08,1.9,0x5b6d72)
    const m=Math.round((along-5)/1.5)
    for(let i=0;i<=m;i++)s.box('steel',u-(along-5)/2+(along-5)*i/m,front+.1,1.9,.09,.1,1.9,0xdfe3e2)
    s.box('base',u,front+.5,high-.9,along,.9,.12,0xc4c9ca)
  }
  glazed(s,-10,front+.05,14,4.6,8.4,1.5,0x6f8f8f)
  glazed(s,-33,front+.05,20,4.6,8.4,1.5,0x6f8f8f)
  glazed(s,31,front+.05,25,4.4,6.2,1.5,0x6f8f8f)
  // White parapet ring, then the clear drum above it.
  curve(s,cu,cv,...all,n,k=>k%4?0x33434a:0xd3d8d8,r,-.6,r,3.5)
  curve(s,cu,cv,...all,n,()=>white,r+.7,3.5,r+.7,5)
  curve(s,cu,cv,...all,n,()=>0xb9bfc0,r,3.5,r+.7,3.5)
  curve(s,cu,cv,...all,n,()=>0xcfd3d3,r+.7,5,r,5)
  curve(s,cu,cv,...all,n,k=>k%3?0x6a8088:0x7d939a,r,5,r,14)
  const at=(k:number,q:number,y:number):[number,number,number]=>{
    const t=all[0]+(all[1]-all[0])*k/n
    return [cu+q*Math.sin(t),cv+q*Math.cos(t),y]
  }
  for(let k=0;k<=n;k++)s.rod(at(k,r+.05,5),at(k,r+.05,14),.055,0xd3dbdc)
  for(const y of [6.8,8.6,10.4,12.2,14])for(let k=0;k<n;k++)s.rod(at(k,r+.05,y),at(k+1,r+.05,y),.05,0xd3dbdc)
  for(let j=0;j<5;j++)curve(s,cu,cv,...all,n,()=>j%2?0x7f8789:0x8f9799,r+.3+.5*j,13.1+.3*j,r+.65+.5*j,13.1+.3*j)
  for(let k=0;k<=n;k+=4){
    s.rod(at(k,r+.1,12.4),at(k,r+2.7,14.4),.07,0xaab0b1)
    if(k%8===0)s.rod(at(k,r+1.3,-.6),at(k,r+1.3,13.4),.13,0xc7cccd)
  }
  curve(s,cu,cv,...all,n,()=>0xa1a7a8,0,14.3,r+.3,14.05)
  s.box('base',cu,-1,7,14,10,14.4,pale)
  // White fin that carries the name over the roof.
  s.box('base',cu+4,1,16.1,9.4,.9,4,white)
  s.box('paint',cu,cv+r+2.4,3.05,6,.14,.62,blue)
  s.box('paint',cu+12,front+9,3.8,1.5,.4,8.4,blue)
  if(labels.exterior)s.sign(labels.exterior,cu+4,1.5,16.4,9,1.8)
}

/** Paju: a dark drum over an ochre canopy, with long wings of glass strips. */
export function paju(s:Site,labels:Labels){
  const front=8,dark=0x55575b,wide=[-Math.PI*.62,Math.PI*.62] as const
  for(const o of [-1,1]){
    s.box('base',o*13.6,-3,2.6,17.4,18,6.6,0xc9cccb)
    s.box('base',o*13.6,-3,.3,17.6,18.2,1.6,0x9a5f3f)
    s.box('base',o*13.6,-3,6,17.8,18.6,.3,0xdfe1df)
    // Clear, white and dark panes alternate without a pattern.
    for(let i=0;i<22;i++){
      const u=o*(5.4+.77*i),k=(i*7+(o>0?3:0))%5
      s.box('paint',u,6.05,3.4,.7,.1,4.3,k<2?0x7f9da3:k===2?0xe7eae8:k===3?0x5c777e:0xaebfc1)
    }
    s.box('base',o*15,4.4,7.3,12,.5,.4,0xdfe1df)
    for(const u of [10,15,20])s.box('base',o*u,4.4,6.6,.3,.3,1.2,0xdfe1df)
  }
  curve(s,0,2,...wide,16,k=>k%2?dark:0x5d5f63,5.6,-.6,5.2,8.6)
  curve(s,0,2,...wide,16,()=>0x77797c,0,8.5,5.2,8.6)
  for(let y=1.6;y<8.4;y+=1.1)curve(s,0,2,...wide,16,()=>0x46484c,5.62-.043*y,y,5.62-.043*y,y+.04)
  s.box('rubber',0,front+.1,1.5,5.4,.4,3.2,0x20282b)
  for(const u of [-2.6,-.9,.9,2.6])s.box('steel',u,front+.34,1.5,.1,.1,3.2,0xbfc4c4)
  s.box('paint',0,front+1.2,4,15,4.6,.42,0xc08a35)
  s.box('base',0,front+1.2,3.74,14.6,4.3,.1,0xd9d4c6)
  s.box('paint',0,front+.6,3.3,4.6,.1,.5,blue)
  for(let i=0;i<8;i++)s.box('steel',0,front-1.6,9+.3*i,7.6,.05,.05,0x6d7479)
  for(const u of [-3.4,-1.1,1.1,3.4])s.rod([u,front-1.6,8.4],[u,front-1.6,11.2],.05,0x6d7479)
  if(labels.exterior)s.sign(labels.exterior,0,front-1.5,10.1,8.4,1.68)
}
