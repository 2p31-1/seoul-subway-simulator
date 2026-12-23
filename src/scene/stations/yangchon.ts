import {HALF,tint} from '../geometry.ts'
import {crossBoard,doorways,type Shed} from './arex-parts.ts'
import {doorMarks} from './goldline.ts'

// Yangchon (G100), the only surface stop of the Gimpo Goldline. A low metal
// house stands over each platform and leaves the two tracks open to the sky.
// One half has a window wall with a view of the bank, the other half plain
// panels around the fare gates. Photos 518, 7076 to 7084, 45543 to 45576 and
// 46774. Every length is estimated from the doors and the panel joints.
const white=0xe9e8e4,metal=0xb6bcc0,frame=0x8d9295,gold=0xa58534
const ceiling=4.25,head=3.2
export function yangchonStation(s:Shed){
  const {b,st,aprons,labels,a,z,f}=s,dir=b.course.dir,roof=f+4.95
  const doors=doorways(b.course,st)
  for(const {left,right,fence} of aprons){
    const k=fence||1,wall=k<0?left:right,track=k<0?right:left,m=(left+right)/2
    const at=(u:number)=>track+k*u,w=Math.abs(wall-track)
    // The same marks as below ground: photo 40250.
    for(const d of doors)doorMarks(b,d,at,f)
    // Skin on the track side above the doors, roof and outer parapet.
    b.sweep('base',a-.2,z+.2,[[at(-.02),f+2.94],[at(-.02),roof],[wall+k*.12,roof],[wall+k*.12,f+head]],metal)
    b.sweep('steel',a-.2,z+.2,[[at(-.08),roof-.02],[at(-.08),roof+.07],[wall+k*.18,roof+.07],[wall+k*.18,roof-.02]],0x8f969a)
    for(let d=a+1.6;d<z;d+=1.6)b.box('base',d,at(-.028),f+3.95,.012,2,.022,0x8e9599)
    // Ribbed strip and white panels lean from the door heads to the deck.
    b.sweep('base',a,z,[[at(.32),f+2.94,1.25],[at(.34),f+3.16,1.25],[at(.62),f+ceiling,1.5]],white)
    for(let h=2.97;h<3.15;h+=.035)b.sweep('base',a,z,[[at(.335),f+h],[at(.335),f+h+.014]],0x9a9c9b)
    for(let d=a+1.55;d<z;d+=1.55)b.rod('base',b.coord(d,at(.345),f+3.17),b.coord(d,at(.612),f+ceiling),.008,0x777a7b,.02)
    // Folded steel deck with cable trays, white beams and tubes of light.
    b.sweep('roof-deck',a,z,[[at(.5),f+ceiling+.32],[wall,f+ceiling+.32]],0xa9aaa8,.8,3.2,undefined,()=>2.6)
    const bays=Math.round((z-a)/3.1),pitch=(z-a)/bays
    for(let i=0;i<=bays;i++){
      const d=Math.min(z-.12,Math.max(a+.12,a+i*pitch))
      b.box('base',d,m,f+ceiling+.05,w-.7,.3,.2,tint(0xd9d8d3,1.7))
      if(i===bays)continue
      for(const u of [1.15,3.1]){
        b.box('steel',d+pitch/2,at(u),f+3.93,.09,.07,1.28,0xd8dbdc)
        b.box('strip',d+pitch/2,at(u),f+3.885,.07,.03,1.24,0xf8fbfc)
        for(const o of [-.5,.5])b.box('steel',d+pitch/2+o,at(u),f+4.25,.012,.6,.012,0x6c7174)
      }
    }
    for(const [u,h] of [[2.1,4.32],[2.45,4.32],[4.1,4.36]])
      b.sweep('steel',a,z,[[at(u),f+h],[at(u+.05),f+h-.05],[at(u+.1),f+h]],0x5c6063)

    // The gates open sideways in the middle of the plain half.
    const plain=[st.d-dir*(st.half-.1),st.d-dir*.6].sort((p,q)=>p-q) as [number,number]
    const glazed=[st.d-dir*.6,st.d+dir*(st.half-.1)].sort((p,q)=>p-q) as [number,number]
    const gate=st.d-dir*9.6,opening=2.3,inner=wall-k*.06
    b.sweep('cement',a,z,[[wall+k*.1,-1.3],[wall+k*.1,f+.12]],0xa9aaa6,2)
    const solid=(from:number,to:number,low:number)=>{
      if(to-from<.05)return
      b.box('base',(from+to)/2,wall,(low+f+ceiling+.35)/2,.12,f+ceiling+.35-low,to-from,tint(white,1.35))
      for(let h=.95;h<4.2;h+=.95)if(f+h>low)
        b.box('base',(from+to)/2,inner-k*.006,f+h,.012,.014,to-from,0x6f7273)
      for(let d=from+1.5;d<to-.3;d+=1.5)b.box('base',d,inner-k*.006,(low+f+ceiling)/2,.012,f+ceiling-low,.014,0x6f7273)
    }
    solid(plain[0],gate-opening,f);solid(gate+opening,plain[1],f)
    solid(gate-opening,gate+opening,f+2.75)
    // Windows from the skirting to the panel under the deck.
    solid(glazed[0],glazed[1],f+head)
    b.sweep('glass',glazed[0],glazed[1],[[wall,f+.12],[wall,f+head]],0xa9cdc9)
    for(const h of [.14,1,1.72,head-.03])b.sweep('steel',glazed[0],glazed[1],[[wall+k*.05,f+h-.04],[wall+k*.05,f+h+.04],[inner,f+h+.04],[inner,f+h-.04]],frame)
    const n=Math.round((glazed[1]-glazed[0])/1.55),step=(glazed[1]-glazed[0])/n
    for(let i=0;i<=n;i++){
      const d=glazed[0]+i*step
      b.box('steel',d,wall,f+(head+.12)/2,.13,head-.12,.075,frame)
      // Every second bay has a small opening sash at sill height.
      if(i<n&&i%2)for(const h of [1.04,1.68])b.box('rubber',d+step/2,inner,f+h,.08,.07,step-.12,0x4b4645)
    }
    // Glazed ends look along the line, with small sashes near the top.
    for(const [end,e] of [[a,-1],[z,1]] as const){
      const x=at(.45+(w-.45)/2),span=w-.45
      b.box('glass',end+e*.05,x,f+1.62,span,3.2,.024,0xb4ccc9)
      for(const h of [.06,1.95,2.55,head])b.box('steel',end+e*.05,x,f+h,span,.09,.1,frame)
      for(let i=0;i<=4;i++)b.box('steel',end+e*.05,x+(i/4-.5)*span,f+1.62,.08,3.2,.1,frame)
      b.box('base',end+e*.05,x,(f+head+roof)/2,span,roof-f-head,.12,metal)
      b.box('cement',end+e*.06,m,(f-.51)/2,w,f+.51,.16,0x777875)
    }
    // Fare gates in an entrance room with green glass outside the wall.
    const deep=5.2,room=(u:number)=>wall+k*u
    b.box('granite',gate,room(deep/2),f-.06,deep,.12,2*opening,0x8b8b89)
    b.box('cement',gate,room(deep/2),(f-1.4)/2,deep-.1,f+1.2,2*opening-.1,0xa3a4a0)
    b.box('base',gate,room(deep/2),f+3.15,deep+.5,.34,2*opening+.6,metal)
    b.box('base',gate,room(deep/2),f+2.955,deep,.03,2*opening,tint(0xc9cac7,2.4))
    b.box('strip',gate,room(deep/2),f+2.93,1.3,.02,.3,0xf8fbfc)
    for(const o of [-1,1]){
      b.box('glass',gate+o*opening,room(deep/2),f+1.45,deep,2.9,.03,0x4f9c8b)
      for(let i=0;i<=3;i++)b.box('steel',gate+o*opening,room(i*deep/3+.04),f+1.45,.08,2.9,.09,frame)
      b.box('steel',gate+o*opening,room(deep/2),f+1.05,deep,.05,.07,0xc9a53a)
    }
    b.box('steel',gate,room(deep),f+2.65,.09,.5,2*opening,frame)
    for(const o of [-1,1])b.box('glass',gate+o*1.62,room(deep),f+1.2,.03,2.4,1.3,0x8fbab0)
    for(let i=0;i<4;i++){
      const d=gate-1.7+i*1.13
      b.box('steel',d,room(1.5),f+.5,1.35,1,.2,0xb9bdbf)
      b.box('rubber',d,room(1.5),f+1.02,1.37,.05,.21,0x26292c)
      b.box('light',d,room(.81),f+.82,.02,.1,.1,i%2?0x3fae66:0xc64336)
    }
    b.face(labels.exterior,gate,room(deep+.26),f+3.15,3.1,.3,k*HALF)

    // Square posts in white panels, with hazard stripes at the foot.
    for(const t of [-3.4,3.2,10]){
      const d=st.d+dir*t,x=at(w-1.05)
      b.box('base',d,x,f+(ceiling+.2)/2,.46,ceiling+.2,.46,tint(white,1.35))
      for(const h of [.95,1.9,2.85])b.box('base',d,x,f+h,.468,.014,.468,0x6f7273)
      for(let j=0;j<4;j++)b.box('paint',d,x,f+.2+j*.15,.475,.075,.475,j%2?0x26282a:0xe3b32c)
    }
    // Name cases in a deep golden frame, hung in front of the wall.
    for(const t of [-14.6,-4.9,1.6,8.2,14.8]){
      const d=st.d+dir*t,x=wall-k*.42
      b.box('paint',d,x,f+2.42,.17,.72,1.42,gold)
      b.face(labels.nameFor(k===st.side),d,x-k*.09,f+2.42,1.32,.64,-k*HALF)
      for(const o of [-.55,.55])b.box('rubber',d+o,x,f+3.45,.03,1.4,.03,0x2b2d2f)
    }
    for(const t of [-2.2,5.6,12.4]){
      const d=st.d+dir*t,x=wall-k*.5
      for(const o of [-1,1])b.box('rubber',d+o*.86,x,f+.23,.47,.46,.09,0x26282c)
      b.box('paint',d,x,f+.435,.44,.05,1.64,0xa87443)
      b.box('rubber',d,x,f+.18,.3,.06,1.64,0x26282c)
      b.face('shadow',d,x,f+.026,.9,2.2,0,0xffffff,-HALF)
    }
    // Information cases beside the gates.
    for(const o of [-1,1]){
      const d=gate+o*(opening+1.05)
      b.box('paint',d,inner-k*.05,f+1.3,.08,2.3,1.5,0x3a3e44)
      for(const j of [-.36,.36])b.box('light',d+j,inner-k*.095,f+1.45,.012,1.1,.62,0xb4babc)
    }
    crossBoard(b,labels.led,st.d+dir*2.2,at(w*.45),f+2.72,2.1,.59,f+ceiling)
    crossBoard(b,labels.platform,st.d-dir*3.9,at(w*.45),f+2.72,2.3,.46,f+ceiling)
    b.box('rubber',gate,wall-k*.3,f+2.72,.14,.48,2.3,0x202226)
    b.face(labels.exit,gate,wall-k*.375,f+2.72,2.2,.4,-k*HALF)
    b.face('shadow',st.d,m,f+.02,w-.4,z-a,0,0xffffff,-HALF)
  }
}
