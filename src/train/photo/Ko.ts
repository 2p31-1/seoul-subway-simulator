import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {type CoachMesh,type Finish,type Surface,type V,chrome,clamp,gel,glyph,ink,led,mix,paint,pane,rubber,sideAt,sides,trim} from '../geometry.ts'
import {placard} from '../printing.ts'

// GTX-A, Hyundai Rotem. A001 front, A701 lamps, and the colour break
// around the first passenger doorway. Contours estimated from the photos.
// https://nimage.newsway.co.kr/photo/2023/09/21/20230921000053_0700.jpg
// https://image.chosun.com/sitedata/image/202401/12/2024011202307_0.jpg
// https://www.ekn.kr/mnt/file/202310/2023102601001393500069444.jpg
// https://www.songjs.com/files/attach/images/711144/814/831/1b9e90b2a5b64596a0ab797a39486479.jpg
const sky=0x56a5de,white=0xf3f3f0,rose=0xd64a96,mask=0x121823,seal=0x090d11

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const s=Math.sign(x),S=sideAt(x+s*.003),b=f.floor
  const band=(a:number,z:number,y:number,h:number,c:number)=>m.sheet(paint,c,S,a,b+y,z,b+h)
  if(Math.abs(x)<f.width/2-.01){
    band(z0,z1,.015,.754,white)
    band(z0,z1,1.744,1.86,rose)
    return
  }
  const cab=Math.abs(z0+f.length/2-.48)<.001
  const split=z1-.794
  if(cab){
    band(z0,split,-.225,.703,sky)
    band(z0,split,.703,.834,rose)
    band(z0,split,1.77,2.349,sky)
    band(split,z1,1.856,2.349,sky)
    band(split,z1,-.225,-.044,sky)
    const door=sideAt(x-s*.01)
    m.sheet(paint,sky,door,split,b-.029,z1-.09,b+.748)
    m.sheet(paint,sky,door,split,b+1.721,z1-.09,b+1.839)
    // Leave the glazing and grab bars on the crew door exposed.
    band(z1-.084,z1,.02,1.853,sky)
    m.sticker(glyph,placard.emblem,sideAt(x+s*.008),z1+.038,b+1.14,-s*.153,.842)
    return
  }
  const mid=(z0+z1)/2,len=z1-z0
  const edge=f.length/2-4,near=Math.abs(mid)>edge
  const blue=near?sky:white
  const door=f.doors.find(d=>Math.abs(d-f.doorWidth/2-z1)<.001)
  if(door!==undefined){
    const color=Math.abs(door)>edge?sky:white
    band(z1,z1+f.doorWidth,1.877,2.348,color)
    band(z1,z1+f.doorWidth,-.214,-.013,color)
  }
  band(z0,z1,-.225,.811,blue)
  band(z0,z1,1.746,2.349,blue)
  // Two 1.65 m lights and their 330 mm body-colour pillar between doors.
  // https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/6-3.jpg
  const halfWindow=Math.max(0,Math.min(len-f.doorWidth-.106,near?1.19:3.63))/2
  if(halfWindow>.075){
    band(z0,mid-halfWindow,.811,1.746,blue)
    band(mid+halfWindow,z1,.811,1.746,blue)
  }else band(z0,z1,.811,1.746,blue)
  // The blue halftone is densest beside the outer two passenger doors.
  if(near||Math.abs(mid)<2||m.distant)return
  const end=mid>0?z1:z0,d=mid>0?-1:1
  const coat=sideAt(x+s*.004)
  for(let i=0;i<9;i++){
    const z=end+d*(.072+i*.128),r=.063-.0058*i
    for(let j=0;j<19;j++){
      const y=b-.152+j*.13+(i%2)*.065
      if(y>b+2.27||y>b+.746&&y<b+1.81&&Math.abs(z-mid)<halfWindow+.07)continue
      m.quad(paint,sky,coat(z-r,y),coat(z,y+r),coat(z+r,y),coat(z,y-r))
    }
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,b=f.floor,base=b-.225,heel=-f.length/2
  const top=g.eave,low=b+.807,high=b+1.958
  // The front sweeps back to the fixed crew window. Ease the lateral
  // radius into the high rake instead of extending the glazing into the cab.
  const coat=(offset=0):Surface=>(x,y)=>{
    const r=Math.abs(x/h),v=clamp((y-b-.12)/(top-b))
    const bow=.31*r*r+.22*r**5+.47*r**15
    const z=heel+.018+.438*v**1.29
    return [x,y,mix(z,g.front,bow)-offset]
  }
  const S=coat(),cap=(q:number)=>top+(f.height-top)*Math.max(0,1-(q/h)**2)**.29
  const row=(a:number,z:number,width:(y:number)=>number,color:number,finish:Finish=paint,depth=0,steps=4)=>{
    const P=coat(depth)
    m.patch(finish,color,(u,v)=>{
      const y=mix(a,z,v)
      return P((1-2*u)*width(y),y)
    },m.detailed?36:20,steps)
  }
  const lip=b+.079
  const rim=(y:number)=>{
    const rise=clamp((y-lip)/.546)
    return .774+.302*(1-(1-rise)**1.38)+.219*clamp((y-lip-.546)/1.73)
  }
  const clear=(y:number)=>{
    const t=clamp((y-low)/(high-low))
    return .992+.146*t-.052*Math.max(0,1-Math.min(t,1-t)*15)**2
  }
  row(base,lip,()=>h,sky)
  row(lip,low,rim,mask,paint,0,9)
  row(high,top,rim,mask)
  row(low,high,clear,0x203748,pane,0,14)
  for(const side of sides){
    const strip=(a:number,z:number,left:(y:number)=>number,right:(y:number)=>number,mat:Finish,c:number,steps:number)=>{
      m.patch(mat,c,(u,v)=>{
        const y=mix(a,z,v)
        return S(side*mix(left(y),right(y),u),y)
      },7,steps)
    }
    strip(lip,top,rim,()=>h,paint,sky,26)
    strip(low,high,clear,y=>clear(y)+.03,rubber,seal,14)
    strip(low,high,y=>clear(y)+.03,rim,paint,mask,14)
    const inside=coat(-.023)
    m.patch(trim,0x2b313a,(u,v)=>{
      const y=mix(low-.32,high+.32,v)
      return inside(side*mix(clear(y),h-.075,u),y)
    },8,24)
    m.patch(rubber,seal,(u,v)=>{
      const y=mix(low,high,v)
      return coat(-.024*u)(side*clear(y),y)
    },1,14)
    const edge=side*rim(top)
    m.patch(paint,sky,(u,v)=>{
      const x=mix(edge,side*h,u)
      return S(x,mix(top,cap(x),v))
    },9,2)
    // Two recessed trapezoidal LED groups per side. The outer cluster
    // lights white at the leading end and the inner cluster red at the tail.
    const y=b+.397
    const block=(a:number,z:number,dy:number,mat:Finish,c:number,depth:number)=>{
      const P=coat(depth)
      m.patch(mat,c,(u,v)=>P(side*(mix(a,z,u)+.64*dy*(2*v-1)),y+dy*(2*v-1)),6,2)
    }
    block(.307,.917,.119,rubber,seal,.005)
    block(.328,.895,.098,trim,0x272e38,.011)
    for(const inner of [false,true]){
      const on=inner===rear,c=inner?0xff2530:0xfff8e7,x0=inner?.348:.6
      if(!m.detailed){block(x0,x0+.232,.078,on?led:gel,on?c:0x565862,.016);continue}
      for(let i=0;i<6;i++)for(let j=-1;j<=1;j++){
        const x=side*(x0+i*.039+.018+j*.033),q=y+j*.052
        m.rod(chrome,0x9398a1,coat(.013)(x,q),coat(.017)(x,q),.019,8)
        m.rod(on?led:gel,on?c:inner?0x874340:0x7b8792,coat(.018)(x,q),coat(.022)(x,q),.016,8)
      }
    }
  }
  const w=rim(top)
  m.patch(paint,mask,(u,v)=>{
    const x=mix(-w,w,u)
    return S(x,mix(top,cap(x),v))
  },36,3)
  m.patch(paint,sky,(u,v)=>{
    const x=Math.sin((u-.5)*Math.PI)*h,y=cap(x)
    return [x,y,mix(S(x,y)[2],g.front,v)]
  },42,1)
  m.patch(trim,0x38414b,(u,v)=>{
    const x=mix(-h,h,u)
    return [x,base,mix(S(x,base)[2],g.front,v)]
  },28,1)
  for(const y of [low-.038,high+.036])row(y,y+.016,q=>rim(q)-.01,0x4c555e,trim,.004,1)
  row(high+.108,top+.073,y=>1.04-.187*((y-high-.108)/.354)**3,seal,rubber,.007)
  // Negative width keeps the text readable looking towards +Z.
  m.sticker(ink,placard.service,coat(.015),.547,b+2.241,-.423,.211)
  m.sticker(ink,placard.destination,coat(.015),-.213,b+2.241,-1.03,.221)
  m.sticker(glyph,rear?placard.tailNumber:placard.number,coat(.013),0,b+.399,rear?-.713:-.537,.181)
  const pivot=coat(.027)(.071,low-.134)
  m.rod(trim,0x252d31,coat()(.071,low-.134),pivot,.049,14)
  const blade=(t:number):V=>coat(.028)(.049-1.097*t,low-.118+t*1.075)
  m.rod(rubber,seal,pivot,blade(.658),.018,7,.013)
  m.tube(rubber,seal,Array.from({length:10},(_,i)=>blade(.37+i*.068)),.012,6)
  if(m.detailed){
    m.rod(trim,0x394149,pivot,blade(.48),.01,6)
    m.rod(rubber,seal,blade(.59),blade(.74),.021,6)
    m.housing(rubber,0x1a222a,coat(.006)(0,high-.012),[.172,.126,.059],.027)
  }
}
