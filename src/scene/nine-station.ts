import type {Platform} from '../course.ts'
import {HALF,PI,tint,type Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'
import type {signs} from './signs.ts'
import {carCentres,chains} from './spare-cars.ts'

type Signs=ReturnType<typeof signs>

// Yeouido and Saetgang have a broad, ribbed light box and recessed pairs
// above the doors. Bongeunsa uses a narrow strip and Seokchon square lights.
// Dimensions and spacing are estimates from platform views, not surveys.
export function nineStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,
  a:number,z:number,f:number,y:number,wall:number,farWall:number,
  bench:(d:number,x:number,s:number)=>void){
  const code=Number(st.stop.code),first=code<=925,third=code>=931
  const roof=f+3.25,mid=st.d,train=b.course.line.train
  const cars=carCentres(b.course,st)
  const paired=st.siding==='outer'||st.siding==='inner'
  const enamel=tint(first?0xe5ecf7:0xf5f8fa,3.15)
  const wallPaint=tint(code===915?0xecf1f4:first?0xf4ecdf:0xfafcfa,3.3)
  const pitches=(pitch:number,offset=0)=>{
    const ds:number[]=[]
    for(let d=mid+offset+Math.ceil((a+.5-mid-offset)/pitch)*pitch;d<z-.5;d+=pitch)ds.push(d)
    return ds
  }

  // The track box continues above the passenger-side suspended ceiling.
  b.sweep('cement',a,z,[[wall,y],[farWall,y]],0x454749,2)
  for(const [x,s] of [[wall,1],[farWall,-1]]){
    const side=aprons.some(p=>p.left===x||p.right===x)
    b.sweep(side?'paint':'cement',a,z,[[x,-.41,.18],[x,f,.58],[x,f+1.73,1.2],[x,roof,.98],[x,y,.25]],
      side?tint(wallPaint,1.35):0x888a89,1.8)
    const face=x+s*.015
    if(side){
      for(const h of [.13,.84,1.63,2.42,3.21]){
        b.sweep('base',a,z,[[face,f+h-.012],[face,f+h]],0x686866)
      }
      for(const d of pitches(2.4)){
        b.box('base',d,face,f+1.63,.012,3.21,.012,0x696967)
      }
      b.sweep('granite',a,z,[[x+s*.024,f],[x+s*.024,f+.13]],0x515454)
      b.sweep('strip',a,z,[[x+s*.07,roof-.25],[x+s*.07,roof-.2]],0xf5fffd)
    }else{
      for(const h of [.42,.71,3.84])b.sweep('steel',a,z,[[face,h],[face,h+.11]],0x494f53)
    }
    for(const d of pitches(12,3)){
      if(side&&Math.abs(d-mid)>=13&&Math.abs(d-mid)<=21)continue
      const h=f+1.55
      b.box('steel',d,x+s*.047,h,.077,.836,1.65,0x6e7174)
      b.face(labels.nameFor(s<0),d,x+s*.092,h,1.6,.8,s*HALF)
    }
    if(side)for(const d of pitches(24,8.8)){
      if(Math.abs(d-mid)>=12&&Math.abs(d-mid)<=23)continue
      b.box('steel',d,x+s*.045,f+1.56,.08,1.02,4.06,0x696d6e)
      b.face(labels.map,d,x+s*.093,f+1.56,3.98,.96,s*HALF)
    }
  }

  // Positive s points from the glazing into the walking area.
  const doorBay=(edge:number,s:number)=>{
    const at=(u:number)=>edge+s*u
    b.sweep('base',a,z,[[at(.058),roof],[at(.058),f+2.94],[at(.308),f+2.94],[at(.308),roof]],0x292b31)
    for(let h=2.97;h<3.25;h+=.044)
      b.sweep('paint',a,z,[[at(.313),f+h],[at(.313),f+h+.013]],0x656771)
    b.sweep('granite',a,z,[[at(.31),f+.006],[at(.46),f+.006]],0x7a7e81)
    if(code===915)b.sweep('ribs',a,z,[[at(1.82),f+.011],[at(2.12),f+.011]],tint(0xfff8e6,1.64),.3)
    // Six tactile tiles per doorway, aligned to the same rolling-stock
    // coordinates as the sliding leaves, including the opposite platform.
    for(const car of cars)for(const off of train.doors){
      const d=car-off
      b.sweep('bumps',d-.90,d+.90,[[at(.58),f+.014],[at(.88),f+.014]],tint(0xfff5e6,1.64),.30,2,
        undefined,undefined,false,undefined,d)
      for(const o of [-1,1]){
        const q=d+o*.746
        b.sweep('paint',q-.148,q+.148,[[0,f+.017],[-s*.125,f+.017]],0x292729,1,.148,
          ()=>at(.875),undefined,false,t=>Math.max(0,1-Math.abs(t-q)/.148))
      }
      if(first){
        for(const delta of [-.46,.46]){
          b.box('steel',d+delta,at(.77),roof-.024,.246,.052,.63,0x87878b)
          b.box('lamp',d+delta,at(.77),roof-.054,.168,.022,.42,0xf4fcff)
          for(const o of [-1,1])
            b.pole('lamp',d+delta+.21*o,at(.77),roof-.054,.083,.021,0xf4fcff)
        }
      }else if(!third){
        b.pole('steel',d,at(.79),roof-.028,.162,.06,0x888889)
        b.pole('lamp',d,at(.79),roof-.06,.128,.022,0xfafaff)
      }
    }
    if(third){
      for(const d of pitches(3,1.5))for(const u of [.87,2.63]){
        b.box('steel',d,at(u),roof-.018,.674,.04,.674,0x77787b)
        b.box('strip',d,at(u),roof-.04,.59,.016,.59,0xf3fbff)
      }
    }else if(!first){
      b.sweep('strip',a,z,[[at(1.64),roof-.049],[at(1.81),roof-.049]],0xfafaff)
    }
  }

  const board=(d:number,x:number,label:string,w:number,h:number)=>{
    const level=f+2.58
    b.box('rubber',d,x,level,w+.068,h+.066,.14,0x38393b)
    b.face(label,d-.074,x,level,w,h,0)
    b.face(label,d+.074,x,level,w,h,PI)
    for(const side of [-1,1]){
      b.box('steel',d,x+side*w*.39,(roof+level+h/2)/2,.037,roof-level-h/2,.037,0x969698)
    }
  }
  const stair=(x:number,d:number,dir:number,width:number)=>{
    const rise=.158,run=.295,count=20
    for(let i=0;i<count;i++){
      const h=(i+1)*rise,t=d+i*run*dir
      b.box('granite',t,x,f+h/2,width,h,run+.003,0xe4e4de)
      b.box('paint',t-.113*dir,x,f+h,width,.017,.052,i%6===0?0xe0b651:0x626566)
    }
    const length=count*run,end=d+length*dir
    for(const o of [-1,1]){
      const xx=x+o*(width/2+.052)
      b.box('paint',d+length*.5*dir,xx,(roof+f)/2,.102,roof-f,length+.34,wallPaint)
      b.rod('steel',b.coord(d,xx-o*.11,f+.8),b.coord(end,xx-o*.11,f+.8+count*rise),.036,0xe7e2da)
      b.rod('strip',b.coord(d,xx-o*.06,f+.21),b.coord(end,xx-o*.06,f+.21+count*rise),.012,0xffeeda)
    }
    const last=end+dir*.16
    b.box('paint',last,x,(roof+f)/2,width+.204,roof-f,.14,wallPaint)
    for(const dy of [.14,.91,1.68,2.45,3.22]){
      const height=dy===.14?.14:.017
      for(const o of [-1,1])
        b.box('base',d+length*.5*dir,x+o*(width/2+.106),f+dy-height/2,.014,height,length+.341,0x65686c)
      b.box('base',last,x,f+dy-height/2,width+.218,height,.155,0x65686c)
    }
    b.box('steel',last+.124*dir,x,f+1.58,1.49,1.49,.106,0x65686c)
    b.face(labels.ads[dir>0?0:1],last+.184*dir,x,f+1.58,1.42,1.42,dir>0?PI:0)
    board(d-dir*.45,x,labels.exit,width,.2*width)
  }

  for(const [index,p] of aprons.entries()){
    const {left,right}=p,width=right-left,centre=(left+right)/2
    const island=paired||p.fence===0
    const s=island?1:p.fence
    const at=(u:number)=>s>0?left+u:right-u
    if(island||s===1)doorBay(left,1)
    if(island||s===-1)doorBay(right,-1)
    const lightX=island?centre:at(width-1.1)
    // Diffuse reflected light between the ceiling fixtures. Vary it over
    // the panel bays without adding per-fixture point lights to the scene.
    b.sweep('light',a,z,[[left,roof,.56],[left+1,roof,1.24],[centre,roof,.85],[right-1,roof,1.24],[right,roof,.56]],
      first?0x95908b:0xa8a6a2,1,.75,undefined,d=>.9-.11*Math.cos((d-mid)*PI/1.5))
    for(let u=1.2;u<width-.4;u+=1.2)
      b.sweep('paint',a,z,[[left+u,roof-.009],[left+u+.016,roof-.009]],0x8f9092)
    for(const d of pitches(1.5))b.box('paint',d,centre,roof-.009,width-.1,.011,.014,0x8f9092)
    if(!third){
      const r=first?.64:.45
      b.sweep('base',a,z,[[lightX-r,roof],[lightX-r,roof-.119],[lightX+r,roof-.119],[lightX+r,roof]],0x73757a)
      for(const u of [-1,0,1]){
        const x=lightX+u*r*.65
        b.sweep('light',a,z,[[x-r*.309,roof-.125],[x+r*.309,roof-.125]],u===0?0xb4c1c9:0xc2cdd3)
        b.sweep('strip',a,z,[[x-r*.295,roof-.13],[x-r*.222,roof-.13]],0xfafaff)
      }
      for(const d of pitches(1.5))b.box('base',d,lightX,roof-.14,2*r,.017,.017,0x75797c)
    }
    for(const d of pitches(4.5,.75)){
      const row=island?[left+2.1,right-2.1]:first?[at(1.8),at(3.03)]:[at(3.42)]
      for(const x of row){
        for(let i=0;i<4;i++){
          const w=.584-i*.118
          b.box('base',d,x,roof-.023-i*.014,w,.033,w,i%2===0?0xeeeae1:0x575755)
        }
      }
    }

    const access=island?centre:at(width-1.27)
    for(const dir of [-1,1]){
      const approach=mid+dir*12.89
      stair(access,mid+dir*14,dir,island?2.24:1.94)
      const dest=code===915?2.12:1.78
      const ends=island?[left+dest,right-dest]:[at(dest),access]
      b.sweep('bumps',approach-.15,approach+.15,[[ends[0],f+.013],[ends[1],f+.013]],tint(0xfff7ea,1.8),.30)
    }
    for(const d of pitches(6)){
      const t=Math.round(Math.abs(d-mid))
      const span=island?width-2.1:width-1.28
      b.box('granite',d,island?centre:at(1.04+span/2),f+.004,span,.007,first?.16:.087,0x333338)
      if(t>=13&&t<=21)continue
      // The side platforms have service piers against the tiled wall,
      // leaving the path beside the doors clear. Islands have a central row.
      if(island||t%12===0){
        const x=island?centre:at(width-.54)
        const h=roof-f
        if(third){
          b.pole('paint',d,x,f+h/2,.473,h,enamel)
          for(const dy of [.14,.91,1.68,2.45,3.22])b.pole('steel',d,x,f+dy,.48,.022,0x757677)
        }else{
          b.box('paint',d,x,f+h/2,.92,h,1.12,wallPaint)
          for(const dy of [.82,1.62,2.42])b.box('base',d,x,f+dy,.936,.016,1.14,0x737477)
        }
        if(third)b.pole('base',d,x,f+.065,.486,.13,0x484743)
        else b.box('base',d,x,f+.065,.974,.13,1.16,0x484743)
        b.face('shadow',d,x,f+.027,2,2,0,0xffffff,-HALF)
        for(const o of island?[-1,1]:[-s]){
          b.box('steel',d,x+o*.504,f+1.54,.052,.7,.54,0x797b7e)
          b.face(labels.pole,d,x+o*.534,f+1.54,.5,.667,o*HALF)
        }
      }
      if(t===6||t===42){
        if(island){
          for(const o of [-1,1])bench(d+3,centre+o*.31,-o)
        }else bench(d,at(width-.49),s)
      }
    }

    const local=index===0?left:right,express=index===0?right:left
    const localSign=index===0?labels.nineLocalPlatform:labels.nineFarLocalPlatform
    const expressSign=index===0?labels.nineExpressPlatform:labels.nineFarExpressPlatform
    for(const d of pitches(24,3)){
      if(paired){
        const inward=index===0?1:-1
        board(d,local+inward*1.84,localSign??labels.platform,2.48,.444)
        board(d,express-inward*1.84,expressSign??labels.platform,2.48,.444)
        board(d,centre,labels.exit,2.12,.42)
      }else{
        const reverse=index===1?labels.farPlatform:labels.platform
        if(reverse)board(d,at(1.77),reverse,2.36,.43)
        board(d,at(4.09),labels.exit,2.12,.43)
        if(island&&labels.farPlatform)board(d,right-1.77,labels.farPlatform,2.36,.43)
      }
    }
    for(const d of pitches(30,-7.5)){
      const x=paired&&st.siding==='inner'?right-1.92:at(1.92)
      if(index===0)board(d,x,labels.led,2.36,.665)
    }
    chains(b,st,p,f)
  }
}
