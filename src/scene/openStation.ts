import {Batch,HALF,PI,type ProfilePoint} from './geometry.ts'
import type {signs} from './signs.ts'
import type {Platform} from '../course.ts'
import {hanLayout,hanSiding} from './han.ts'
import {gapAt,sidingAt} from './way.ts'

type Signs=ReturnType<typeof signs>
export type Apron={left:number,right:number,fence:number}

// KORAIL gates have nearly floor-to-ceiling glazing in black gaskets.
// The fixed lights sit on the track side of the moving door pockets.
export function stationDoors(b:Batch,labels:Signs,positions:number[],edge:number,s:number,f:number,
  width:number,line:number,a:number,z:number,leaves?:[Batch,Batch]){
  const x=edge+s*.18,top=f+2.27
  const trim=labels.korail?0x175099:line
  const metal=labels.korail?0xc6c8c8:0x9b9fa3
  const xx=x-s*.12
  b.sweep('base',a,z,[[xx,top,.57],[xx,top+.65],[x+s*.12,top+.65],[x+s*.12,top],[xx,top,.57]],metal)
  for(const v of [-1,1]){
    const q=x+v*.124
    b.sweep('paint',a,z,[[q,top+.068],[q,top+.099]],trim)
    for(const h of [.32,.55])b.sweep('base',a,z,[[q,top+h],[q,top+h+.009]],0x787e85)
  }
  b.sweep('steel',a,z,[[x-.128,top+.645],[x-.128,top+.678],[x+.128,top+.678],[x+.128,top+.645]],0x646970)
  const fixed=(lo:number,hi:number)=>{
    const count=Math.ceil((hi-lo)/1.68)
    for(let j=0;j<count;j++){
      const l=(hi-lo)/count,d=lo+(j+.5)*l
      if(l<.15)continue
      const pane=x-s*.045
      b.box('steel',d-l/2+.04,pane,f+1.13,.125,2.26,.08,metal)
      b.box('base',d,pane,f+.094,.092,.188,l,0x93989c)
      b.box('glass',d,pane,f+1.205,.024,2.02,l-.08,0x95abb0)
      for(const h of [f+.201,top-.044])b.box('rubber',d,pane,h,.063,.046,l-.08,0x222528)
      for(const dir of [-1,1])b.box('rubber',d+dir*(l*.5-.055),pane,f+1.196,.061,1.955,.032,0x222628)
      b.box('paint',d,pane,f+1.02,.031,.041,l-.11,0x9ebec3)
      if(j===0&&l>.7)b.face(labels.operator,d,pane-s*.021,f+1.31,.407,.11,-s*HALF)
    }
  }
  let cursor=a
  positions.forEach((d,i)=>{
    fixed(cursor,d-width*.5)
    cursor=d+width*.5
    for(const o of [-1,1]){
      const leaf=leaves?.[o<0?0:1]??b
      const mid=d+o*width*.25,px=x+s*.058,span=width*.5-.01
      leaf.box('glass',mid,px,f+1.203,.028,2.04,span,0x99b9c3)
      leaf.box('steel',mid,px,f+.068,.058,.136,span,metal)
      for(const h of [f+.156,top-.064])leaf.box('rubber',mid,px,h,.046,.082,span,0x202226)
      leaf.box('rubber',d+o*.034,px,f+1.16,.049,2.08,.064,0x1d2226)
      leaf.box('rubber',d+o*(width*.5-.032),px,f+1.16,.049,2.08,.059,0x1d2226)
      leaf.box('paint',mid,px,f+1.036,.033,.058,span-.106,0xbfe1c8)
      leaf.box('paint',d+o*.128,px,f+1.36,.04,.143,.098,0xf0f0f0)
      leaf.box('paint',d+o*.128,px,f+1.344,.042,.051,.076,0x2760a1)
      b.box('base',d+o*(width*.5+.023),x,f+1.137,.235,2.274,.111,metal)
      b.box('paint',d+o*(width*.5+.19),edge+s*1.28,f+.017,.61,.01,.066,trim)
      b.box('base',d+o*width*.5,x,top+.33,.25,.657,.014,0x777f82)
    }
    b.box('rubber',d,x,top+.662,.241,.067,.44,0x313638)
    for(let j=-1;j<=1;j++)b.box('light',d+j*.141,x,top+.675,.248,.029,.126,j===0?0xd48b39:0x539778)
    if(labels.header)b.face(labels.header,d,xx-.012*s,top+.21,1.02,.169,-s*HALF)
    if(i%2===1&&i<positions.length-1){
      const mid=(d+positions[i+1])/2
      const w=Math.min(2.89,positions[i+1]-d-width-.16)
      if(w>1.65)b.face(labels.name,mid,xx-.013*s,top+.331,w,.531,-s*HALF)
    }
  })
  fixed(cursor,z)
}

type Bench=(d:number,x:number,s:number)=>void
export function openStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number,bench:Bench){
  const a=st.d-st.half,z=st.d+st.half
  const hub=st.stop.name==='용산'
  const arch=['성수','고잔','상록수'].includes(st.stop.name)
  const suin=['달월','월곶','소래포구','인천논현','호구포','남동인더스파크','원인재'].includes(st.stop.name)
  const gyeonggang=b.course.line.code.startsWith('Kh')
  const gyeongui=/^K[ci]/.test(b.course.line.code)
  const green=b.course.line.code.startsWith('K2')
  const fascia=green?0x337867:suin?0xa8adb1:gyeonggang?0x75879b:gyeongui?0xadb5b9:labels.korail?0x2e5986:0x546780
  const roof=hub?4.73:suin?5.42:gyeonggang?5.07:gyeongui?4.85:4.62
  for(const {left,right,fence} of aprons){
    const w=right-left,center=(left+right)/2
    const side=left>0?1:-1
    for(const end of [a,z]){
      b.box('cement',end,center,(f-.51)/2,w,f+.51,.16,0x777875)
      b.box('granite',end,center,f-.085,w,.161,.18,0xc9ccc8)
      for(let j=0;j<4;j++)b.box('steel',end,center,f+.19+j*.31,w,.04,.04,0x899197)
      const n=Math.ceil(w/1.2)
      for(let j=0;j<=n;j++)b.box('steel',end,left+.043+j*(w-.086)/n,f+.56,.05,1.13,.06,0x888d90)
    }
    if(fence){
      const x=fence<0?left:right
      b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.32],[x-fence*.16,f+.32],[x-fence*.16,f]],0x9b9c98,2)
      for(const h of [.52,.89,1.27])b.sweep('steel',a,z,[[x,f+h],[x,f+h+.042],[x-fence*.062,f+h+.042]],0x858d93)
      for(let d=a;d<z;d+=1.8)b.box('steel',d,x,f+.8,.091,1.12,.063,0x8d9499)
    }
    const span=w+(gyeonggang||gyeongui?1.23:.68)
    if(suin){
      curvedCanopy(b,a,z,left-.86,right+.86,roof,.64,0x7d8384)
      if(fence){
        const x=fence<0?left:right
        b.sweep('glass',a,z,[[x,f+.33],[x,roof]],0xa9dacf)
        for(let d=a;d<=z;d+=3.24)b.box('base',d,x,(roof+f)/2,.14,roof-f,.114,0xa7aeb1)
      }
    }else if(!arch){
      const prof:ProfilePoint[]=[[center-span/2,roof+.22],[center,roof+.48],[center+span/2,roof+.22],
        [center+span/2,roof,.66],[center,roof,.92],[center-span/2,roof,.66]]
      const panel=(start:number,end:number)=>{
        b.sweep('base',start,end,prof,hub?0x626568:0x858c8c)
      }
      if(belowConcourse(st))panel(a,z)
      else{
        panel(a,st.d-6);panel(st.d+6,z)
        for(const dir of [-1,1]){
          const l=center+dir*1.17,r=center+dir*span/2
          b.sweep('base',st.d-6,st.d+6,[[l,roof],[l,roof+.21],[r,roof+.21],[r,roof],[l,roof]],0x858c8c)
        }
      }
      for(const d of [a,z]){
        b.box('paint',d,center,roof+.126,span,.32,.12,fascia)
        b.box('steel',d,center,roof-.039,span,.041,.14,0x919698)
      }
      for(const s of [-1,1]){
        const x=center+s*span/2
        b.sweep('paint',a,z,[[x,roof-.064,.52],[x,roof+.244],[x-s*.07,roof+.244]],hub?0x51565d:fascia)
        for(const off of [.1,.19,.31])b.sweep('steel',a,z,[[x+s*.022,roof+off-.083],[x+s*.022,roof+off-.064]],0xbcc0c1)
      }
    }
    const h=arch?5.52:roof
    for(const s of [-1,1]){
      const x=center+s*(w/2-1.08)
      b.sweep('steel',a,z,[[x-.11,h-.27],[x-.11,h-.18],[x+.11,h-.18],[x+.11,h-.27]],0x83878b)
      for(let d=a+1.5;d<z-1;d+=2.95)b.box('lamp',d,x,h-.29,.144,.047,2.79,0xdce8f9)
    }
    const bays=Math.ceil((z-a)/7.3),pitch=(z-a)/bays
    for(let i=0;i<bays;i++){
      const d=a+(i+.5)*pitch
      if(belowConcourse(st)||Math.abs(d-st.d)>5.95)b.box('base',d,center,h-.11,span,.206,.174,0x606367)
      const stairBay=Math.abs(d-st.d)<11
      const xs=stairBay?[center-1.41,center+1.41]:[center]
      for(const x of xs){
        const r=hub?.38:.192
        if(hub)b.pole('base',d,x,(h+f)/2,r,h-f,0xd6d6d0)
        else{
          b.box('paint',d,x,(h+f)/2,.25,h-f,.29,0x909493)
          for(const o of [-1,1])b.box('steel',d+o*.144,x,(h+f)/2,.37,h-f,.037,0xaeb5b5)
        }
        b.pole('steel',d,x,f+.127,r+.031,.254,0x717a82)
        b.face('shadow',d,x,f+.036,2.16,2.8,0,0xffffff,-HALF)
        for(const o of [-1,1]){
          if(!hub)b.rod('steel',b.coord(d,x,h-.88),b.coord(d,x+o*1.23,h-.18),.06,0x777d83,.118)
          if(stairBay)continue
          const q=x+o*(r+.024)
          b.box('base',d,q,f+1.6,.06,1.52,.42,0x8f9395)
          b.face(labels.pole,d,q+o*.035,f+1.6,.38,1.49,o*HALF)
        }
      }
      if(stairBay||i===bays-1)continue
      const mid=d+pitch/2
      if(i%3===0){
        b.box('steel',mid,center,f+1.7,.133,.882,3.95,0x454951)
        for(const o of [-1,1]){
          b.face(labels.name,mid,center+o*.071,f+1.7,3.82,.798,o*HALF)
          b.box('steel',mid+o*1.62,center,f+.65,.094,1.3,.094,0x7c8589)
        }
      }else if(i%3===1)bench(mid,center,side)
      if(i%2===0){
        const sign=i%6===0?labels.led:labels.platform
        const x=center-side*.55
        b.box('rubber',d+1.37,x,h-.91,2.505,.578,.17,0x292f33)
        for(const o of [-1,1]){
          b.face(sign,d+1.37+o*.091,x,h-.91,2.41,.504,o>0?PI:0)
          b.box('steel',d+1.37,x+o*.83,h-.332,.035,.664,.035,0x74787b)
        }
      }
    }
    stairs(b,st,center,f,labels,hub)
  }
  const gapOuter=gapAt(b.course,st.d),outside=Math.min(0,sidingAt(b.course,st.d))
  const lo=Math.min(aprons[0].left,outside-2),hi=Math.max(aprons.at(-1)!.right,gapOuter-outside+2)
  b.sweep('cement',a,z,[[lo,-1.36],[lo,-.42],[hi,-.42],[hi,-1.36]],0x767771,2.2)
  if(!hub&&!labels.korail)for(const x of [lo,hi]){
    const s=x===lo?-1:1
    b.sweep('cement',a,z,[[x-s*.18,-.42],[x-s*.18,.92],[x,.92],[x,-1.32]],0xb1afa9,1.78)
    b.sweep('steel',a,z,[[x,1.02],[x,1.064],[x-s*.096,1.064]],0x777d7e)
  }
  if(arch){
    const gojan=st.stop.name==='고잔',sangnok=st.stop.name==='상록수'
    const rib=gojan?0x1f6749:sangnok?0x9d9c8d:0x275b49
    if(sangnok){
      const x=(lo+hi)*.5
      curvedCanopy(b,a,z,lo-.55,x-.66,6.31,1.37,rib)
      curvedCanopy(b,a,z,x+.66,hi+.55,6.31,1.37,rib)
    }else curvedCanopy(b,a,z,lo-.74,hi+.74,5.95,gojan?3.07:2.68,rib,true,gojan)
    for(const x of [lo,hi]){
      for(let d=a;d<=z;d+=6.24)b.box('paint',d,x,2.77,.267,6.88,.243,rib)
      b.sweep('glass',a,z,[[x,1.27],[x,5.94]],0x9dc7b1)
    }
  }else if(hub)yongsan(b,st,labels,gap/2,f)
  else if(!belowConcourse(st))overpass(b,st,lo,hi,fascia)
  catenary(b,st,lo,hi,hub,arch)
}

function stairs(b:Batch,st:Platform,x:number,f:number,labels:Signs,hub:boolean){
  if(belowConcourse(st)){
    const d=st.d
    b.box('rubber',d,x,f-.139,2.16,.039,14.02,0x202423)
    for(let j=0;j<3;j++)b.box('paint',d-6.84+j*.306,x,f-.016-.046*j,2.12,.041,.305,0xa6a6a2)
    b.box('bumps',d-7.32,x,f+.013,2.18,.025,.4)
    for(const s of [-1,1]){
      const q=x+s*1.09
      b.box('granite',d,q,f+.168,.14,.336,14.1,0xb6b7b6)
      for(const h of [.69,1.03])b.pipe('steel',d-7,d+7,q,f+h,.034,0xd9dfe1)
      for(let i=-7;i<=7;i++)b.pole('steel',d+i,q,f+.677,.029,.73,0xcbcdcd)
      b.box('steel',d-7.15,x+s*.8,f+3.03,.047,1.21,.044,0x777f89)
    }
    b.box('rubber',d-7.15,x,f+2.39,2.35,.57,.19,0x141e26)
    b.face(labels.exit,d-7.25,x,f+2.39,2.28,.535,0)
    b.box('steel',d+7,x,f+.54,2.24,1.08,.116,0xb5bbbd)
    return
  }
  const base=st.d-7.8,top=hub?8.2:7.62,w=2.14
  const n=Math.ceil((top-f)/.163),pitch=14.4/n
  for(let j=0;j<n;j++){
    const d=base+j*pitch,h=(j+1)*(top-f)/n
    b.box('cement',d,x,f+h/2,w,h,pitch+.006,0x959491)
    b.box('steel',d-pitch*.41,x,f+h,w,.018,.057,0xcdc9bf)
    if(!(j%6))b.box('paint',d-pitch*.23,x,f+h+.01,w,.018,.032,0xe1a440)
  }
  for(const o of [-1,1]){
    const xx=x+o*w*.5
    for(const h of [.28,.96])b.rod('steel',b.coord(base,xx,f+h),b.coord(base+14.4,xx,top+h),.038,0xc7c9c5)
    for(let i=0;i<12;i++){
      const q=i/12
      b.box('steel',base+14.4*q,xx,f+.53+q*(top-f),.054,.87,.051,0x818787)
    }
    b.box('steel',base-.67,x+o*.8,f+2.989,.048,.77,.048,0x899393)
  }
  b.box('base',base-.67,x,f+2.41,2.35,.601,.174,0x162434)
  b.face(labels.exit,base-.77,x,f+2.41,2.29,.55,0)
  b.box('bumps',base-1.1,x,f+.011,w,.024,.33)
}

function overpass(b:Batch,st:Platform,left:number,right:number,fascia:number){
  const d=st.d+5,x=(left+right)/2,span=right-left+2.6
  b.box('cement',d,x,7.04,span,1.16,14.2,0x8b8984)
  b.box('base',d,x,9.69,span-.44,4.33,13.62,0x9c9fa1)
  b.box('paint',d,x,11.93,span+.64,.36,14.85,fascia)
  for(const s of [-1,1]){
    const end=d+s*6.85
    b.box('steel',end,x,9.54,span-.65,2.5,.09,0x436072)
    b.box('paint',end,x,8.45,span-.43,.19,.2,0xc6c7c3)
    b.box('steel',end,x,10.13,span-.65,.066,.17,0xa7abab)
    const n=Math.floor(span/1.52)
    for(let j=0;j<n;j++){
      b.box('base',end,x+(j-(n-1)/2)*1.52,9.52,.092,2.56,.16,0xbac0c1)
    }
    const col=x+s*(span*.5-.6)
    for(const t of [-1,1])b.box('cement',d+t*4.61,col,2.1,.77,9.84,.74,0xbab7b0)
    b.box('base',d,col,8.82,1.58,5.04,14,0xbabaaf)
  }
}

function yongsan(b:Batch,st:Platform,labels:Signs,origin:number,f:number){
  // Left to right on the Namyeong approach: Gyeongui–Jungang,
  // commuter/express platforms, then the intercity and high-speed islands.
  const dir=b.course.dir,mid=st.d
  const jungang=b.course.line.code.startsWith('Kc')
  if(jungang)origin+=32*dir
  const x=origin+dir*12,span=166
  // Keep facade spandrels coplanar. The railway curves through the building.
  const frame=b.frame(mid)
  const shell=(key:string,d:number,q:number,h:number,w:number,height:number,l:number,color:number)=>{
    const p=b.coord(mid,q,h)
    b.block(key,p.x+(d-mid)*frame.dx,p.y,p.z+(d-mid)*frame.dz,w,height,l,color,frame.yaw)
  }
  if(jungang)stationYard(b,st,origin)
  b.sweep('stone',mid-108,mid+108,[[x-85,-.55,.45],[x+85,-.55,.45]],0x675f55,1.5)
  shell('base',mid,x,7.48,span,1.48,197,0x666865)
  shell('base',mid,x,14.39,span-1,12.55,195,0xb7b9b8)
  shell('base',mid,x,31.53,span-4,22.08,159,0xd5d4d0)
  for(let n=-6;n<=6;n++){
    const d=mid+n*15
    shell('base',d,x,6.42,span,.74,1.04,0x494a4a)
    shell('steel',d,x,5.99,span,.17,1.26,0x4e5255)
    shell('base',d+7.5,x,6.36,span,.69,.54,0x545556)
    for(const k of [-1,1]){
      const tray=origin+k*3.06
      b.box('steel',d,tray,5.51,.65,.103,.082,0x858689)
      b.box('steel',d,tray,(6.05+5.51)*.5,.059,.54,.083,0x878584)
      b.box('base',d,tray,4.87,.82,.19,1.36,0x71716e)
      b.box('lamp',d,tray,4.76,.63,.048,1.19,0xd8ebff)
    }
  }
  for(const k of [-1,1]){
    for(let j=0;j<4;j++){
      const q=origin+k*(2.82+j*.135)
      b.sweep('steel',mid-96,mid+96,[[q-.054,5.61],[q,5.553],[q+.054,5.61],[q,5.67]],j===0?0x755649:0x696a6e)
    }
  }
  for(const off of [jungang?0:-32,-16,16,32,48,64]){
    const q=origin+off*dir
    const commuter=off<=16
    const w=commuter?8.4:8.62
    const height=commuter?f:.58
    const l=q-w/2,r=q+w/2
    b.sweep('cement',mid-103.5,mid+103.5,[[l,-.72,.5],[l,height],[r,height],[r,-.72,.5]],0x8f918e,2.51)
    b.sweep('granite',mid-103.5,mid+103.5,[[l,height+.004],[q,height+.004,1.18],[r,height+.004]],0xc8cbcb,2)
    b.sweep('base',mid-102,mid+102,[[l-.22,5.09],[l-.22,4.73],[r+.22,4.73],[r+.22,5.09]],0x757677)
    for(const s of [-1,1]){
      b.box('cement',mid+s*103.5,q,(height-.72)/2,w,height+.72,.26,0x959796)
      b.box('base',mid+s*102,q,4.91,w+.44,.36,.16,0x757677)
      const tip=mid+s*103.24
      for(let i=-4;i<=4;i++)b.box('steel',tip,q+i*(w-.24)/8,height+.61,.058,1.22,.058,0x999da0)
      for(const y of [.22,.64,1.19])b.box('steel',tip,q,height+y,w-.22,.045,.046,0xa7a9aa)
      b.box('base',tip-s*1.2,q,height+1,.86,2,.69,0x888e8f)
      for(let j=0;j<6;j++)b.box('steel',tip-s*.84,q,height+.52+j*.074,.64,.036,.05,0x494e51)
      const access=mid+s*63
      b.box('base',access,q,2.67,2.72,4.31,6.3,0x888c8c)
      for(const k of [-1,1]){
        b.box('steel',access,q+k*1.375,height+1.64,.069,1.26,4.93,0x31465a)
        for(const j of [-1,0,1])b.box('paint',access+j*1.43,q+k*1.42,height+1.64,.044,1.32,.068,0xa8adaf)
      }
    }
    for(const k of [-1,1]){
      const edge=q+k*(w*.5-.27)
      const lamp=edge-k*.63
      b.sweep('paint',mid-103,mid+103,[[edge-.12,height+.015],[edge+.12,height+.015]],0xebbd47)
      b.sweep('lamp',mid-101,mid+101,[[lamp-.066,4.71],[lamp+.066,4.71]],0xdde9ff)
      if(commuter){
        const a=mid-101.5,z=mid+101.5
        b.sweep('glass',a,z,[[edge,f+.14],[edge,f+2.23]],0x8ca2a7)
        b.sweep('base',a,z,[[edge-.1,f+2.9],[edge-.1,f+2.21],[edge+.1,f+2.21],[edge+.1,f+2.9]],0xb4babd)
        b.sweep('paint',a,z,[[edge+k*.11,f+2.27],[edge+k*.11,f+2.31]],off===-32?0x76bdae:0x194881)
        for(const y of [f+.095,f+2.18])b.sweep('rubber',a,z,[[edge,y-.047],[edge,y+.047]],0x26292b)
        for(let j=-60;j<=60;j++){
          const d=mid+j*1.69
          b.box('base',d,edge,f+1.12,.14,2.25,.097,0x8f9498)
          b.box('rubber',d+.058,edge,f+1.12,.057,2.16,.024,0x282d30)
          if(!(j%4)&&labels.header)b.face(labels.header,d,edge+k*.112,f+2.5,1.26,.21,k*HALF)
        }
      }
    }
    for(let i=-6;i<=6;i++){
      const d=mid+i*15
      b.pole('base',d,q,3.33,.594,6.66,0xbcbdb9)
      b.pole('steel',d,q,height+.15,.633,.3,0x676c72)
      b.box('base',d,q,5.81,2.54,.85,1.67,0x747572)
      b.box('steel',d,q,4.72,w+.4,.22,.31,0x707378)
    }
  }
  for(const face of [-1,1]){
    const end=mid+face*dir*97.5
    const side=dir*face
    for(const y of [9.76,14.56,18.53]){
      shell('steel',end,x,y,span-3,2.62,.51,0x394957)
      shell('paint',end,x,y-1.37,span-1,.47,1.16,0xd1d0c9)
      shell('base',end,x,y+1.37,span-1,.23,1.18,0x848681)
      shell('base',end,x,y+.27,span-3,.091,.67,0x9d9e99)
      for(let j=-44;j<=44;j++)shell('base',end,x+j*1.81,y,.085,2.62,.68,0x8c9193)
    }
    for(let j=-5;j<=5;j++)shell('base',end,x+j*15,14.4,1.06,12.74,1.25,0xacafac)
    const upper=mid+side*79.5
    for(const y of [22.78,26.05,29.51]){
      shell('steel',upper,x,y,span-8,1.72,.44,0x59636a)
      shell('base',upper,x,y-.96,span-8,.28,.81,0xdadbd6)
      for(let i=-28;i<=28;i++)shell('base',upper,x+i*2.7,y,.128,1.72,.58,0x959697)
    }
    for(const j of [-68,-31,39,68])shell('base',upper,x+dir*j,31.75,6.48,22.9,2.03,0xc5c7c6)
    shell('base',upper,x,42.65,span-3,.482,1.7,0xbcc1c3)
    for(let i=-26;i<=26;i++)shell('base',upper,x+i*3,36,.038,11.82,.31,0x979a9b)
    for(const k of [-1,1]){
      const offset=x+dir*(k===1?59:-57)
      shell('base',upper+side*1.3,offset,35.14,18.64,8.31,2.19,0xc1c4c2)
      for(let i=0;i<6;i++)shell('steel',upper+side*2.48,offset,32.4+i*.96,16,.33,.26,0x797f84)
    }
    const sign=mid+side*77.6,q=x+dir*37
    shell('base',sign,q,47.57,26.3,10.19,2.18,0x47494c)
    if(labels.mall)b.face(labels.mall,sign+side*1.9,q,47.57,26.05,10.12,side===1?PI:0)
  }
  // East rotunda and west enclosed link bridge.
  const east=x-dir*87
  b.pole('steel',mid-57*dir,east,18.85,15.86,38.4,0x38556a)
  for(let i=0;i<=9;i++)b.pole('paint',mid-57*dir,east,i*4.23,16.09,.35,0xbebfbc)
  b.pole('base',mid-57*dir,east,38.68,16.4,1.64,0xcdcece)
  for(let j=-3;j<=3;j++)shell('base',mid+j*14,x,44.6,24,4.15,11,0x878a8c)
  for(const k of [-1,1]){
    const off=x+k*75
    for(let i=-7;i<=7;i++){
      shell('base',mid+i*10,off,43.61,6.5,2.4,7,0xc1c2bf)
      shell('steel',mid+i*10,off,44.86,6.42,.113,6.93,0x727676)
    }
  }
  const d=mid-dir*67,west=x+dir*97
  b.box('steel',d,west,15.64,34,4.52,6.48,0x354e5f)
  for(const h of [13.33,17.91])b.box('base',d,west,h,34.15,.67,6.76,0xbcbdb7)
  for(let j=-10;j<=10;j++)b.box('base',d,west+1.63*j,15.69,.106,4.66,6.68,0x8c9495)
  for(const off of [-54,78]){
    for(let i=-5;i<=5;i++){
      const col=origin+dir*off
      b.box('cement',mid+i*17,col,2.7,1.73,8.43,1.63,0x818380)
      b.box('cement',mid+i*17,col,5.82,3.31,.94,2.95,0xa09f9c)
    }
  }
}

const lowConcourse=new Set(['남영','성수','당산','구의','강변','뚝섬','신대방','대림','구로디지털단지','잠실나루',
  '고잔','상록수','한대앞','중앙','초지','정왕','신길온천','원인재','호구포','월곶','인천논현','소래포구','남동인더스파크','달월'])
export const belowConcourse=(st:Platform)=>lowConcourse.has(st.stop.name)

// Curved rafters and longitudinal purlins follow each platform's curvature.
// Seongsu has a central roof light, Gojan has green translucent outer spans.
function curvedCanopy(b:Batch,a:number,z:number,lo:number,hi:number,y:number,rise:number,
  steel:number,glazed=false,green=false){
  const n=14
  const height=(i:number)=>y+rise*(1-(2*i/n-1)**2)
  const width=(hi-lo)/n
  for(let i=0;i<n;i++){
    const x=lo+i*width,h=height(i),next=height(i+1)
    const light=glazed&&(green||Math.abs(i+.5-n/2)<2||i<=1||i>=n-2)
    b.sweep(light?'glass':'base',a,z,[[x,h],[x+width,next]],light?green?0x55c39b:0xe9e6d8:0x747b7a)
    b.sweep('paint',a,z,[[x,h-.12],[x+.071,h-.12],[x+.071,h+.03],[x,h+.03]],steel)
    for(let d=a;d<z;d+=glazed?3.12:6.24)
      b.rod('paint',b.coord(d,x,h-.154),b.coord(d,x+width,next-.154),.073,steel,.142)
  }
  for(const x of [lo,hi])b.sweep('base',a,z,[[x,y-.31],[x,y+.12]],steel)
}

function catenary(b:Batch,st:Platform,left:number,right:number,hub:boolean,arch:boolean){
  const c=b.course,h=c.line.train.wire
  if(!h)return
  const a=st.d-st.half,z=st.d+st.half
  for(let d=Math.ceil((a-2)/30)*30+2;d<z;d+=30){
    const gap=gapAt(c,d),siding=sidingAt(c,d)
    const han=hanLayout(c,d)
    const roads=han?[...han.positions,...hanSiding(c,d)]:[0,gap,...(siding?[siding,gap-siding]:[])]
    if(hub&&c.line.code.startsWith('Kc'))roads.push(...yardRoads(gap/2+32*c.dir,c.dir))
    const min=Math.min(left,Math.min(...roads)-2.25),max=Math.max(right,Math.max(...roads)+2.25)
    const span=max-min,center=(max+min)*.5,top=hub?6.04:6.22
    if(!hub&&!arch){
      for(const x of [min,max]){
        b.box('base',d,x,.04,.39,1.61,.43,0x999b9c)
        b.box('steel',d,x,top/2,.168,top+.88,.219,0x899293)
        for(const s of [-1,1])b.box('steel',d+s*.111,x,top/2,.242,top+.88,.027,0x989d9d)
        const t=x===min?1:-1
        b.rod('steel',b.coord(d,x,top-.91),b.coord(d,x+t*1.36,top),.053,0x747a7c,.098)
      }
      const n=Math.ceil(span/.81)
      b.box('steel',d,center,top+.426,span,.076,.123,0x838786)
      for(let i=0;i<n;i++){
        b.rod('steel',b.coord(d,min+span*i/n,top+(i%2)*.43),
          b.coord(d,min+span*(i+1)/n,top+((i+1)%2)*.43),.031,0x72797c,.064)
      }
    }
    b.box('steel',d,center,top,span,.092,.156,0x707776)
    for(const x of roads){
      b.pole('base',d,x,(h+1.12+top)/2,.063,top-h-1.09,0x776653)
      for(let k=0;k<4;k++)b.pole('paint',d,x,top-.085-k*.057,.101,.027,0x8f806c)
      b.rod('steel',b.coord(d,x-.97,top),b.coord(d,x-.512,h+.093),.023,0x75726d)
      b.box('steel',d,x-.283,h+.059,.744,.038,.037,0x8c8580)
    }
  }
}

// Approximated views across the station yard from Gyeongui–Jungang.
// The Line 1 route builds these running tracks in the Han approach instead.
function yardRoads(x:number,dir:number){
  return [-22,-10,-6,6,10,22,26,38,42,54,58,70].map(q=>x+dir*q)
}
function stationYard(b:Batch,st:Platform,x:number){
  const a=st.d-137,z=st.d+137
  const roads=yardRoads(x,b.course.dir),lo=Math.min(...roads)-2,hi=Math.max(...roads)+2
  b.sweep('stone',a,z,[[lo,-8],[lo,-.58],[hi,-.58],[hi,-8]],0x80756c,2)
  for(const d of [a,a+30,z-30,z]){
    b.box('steel',d,(lo+hi)*.5,6.1,hi-lo+.22,.26,.18,0x838686)
    for(const u of [lo,hi])b.box('steel',d,u,2.88,.234,6.84,.237,0x878889)
    for(const q of roads)b.box('steel',d,q,5.4,.041,1.62,.042,0x524a46)
  }
  for(const q of roads){
    b.sweep('stone',a,z,[[q-1.92,-.49,.5],[q-1.24,-.26],[q+1.24,-.26],[q+1.92,-.49,.5]],0xb9b5a6,1.73)
    for(const s of [-1,1]){
      const u=q+s*.751
      b.sweep('steel',a,z,[[u-.047,-.18],[u-.037,0],[u+.037,0],[u+.047,-.18]],0x7f6053)
      b.box('base',st.d+s*136,q,.29,1.87,.92,.57,0x524842)
      b.box('paint',st.d+s*135.68,q,.52,1.96,.24,.17,0xb9772e)
    }
    for(let d=a;d<z;d+=.72)b.box('sleeper',d,q,-.212,2.24,.11,.23,0x817b76)
    for(const y of [4.6,5.7])b.sweep('steel',a,z,[[q-.018,y-.015],[q,y+.016],[q+.018,y-.015]],0x725e4d)
  }
}
