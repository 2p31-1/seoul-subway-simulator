import {MeshBasicMaterial} from 'three'
import type {Platform} from '../course.ts'
import {HALF,PI,type Batch} from './geometry.ts'
import type {LightMode,Surfaces} from './materials.ts'
import type {Apron} from './openStation.ts'
import {platformDetails} from './platform-details.ts'
import {stationSurvey} from './station-survey.ts'
import type {signs} from './signs.ts'

type Signs=ReturnType<typeof signs>
type Bench=(d:number,x:number,s:number)=>void
const trim=0x959fa3,white=0xe3e5e3,silver=0xbcc4c8,ink=0x262e38
export const daylight='arex-skylight'
export function airportLight(kit:Surfaces,mode:LightMode){
  if(!kit.has(daylight))return
  kit.material(daylight).color.setHex(mode==='day'?0xc5e7ff:mode==='dusk'?0xffc7a1:0x27374e)
}

// AREX emergency_incheon.pdf (B4), emergency_incheonT2.pdf (B3).
// Both stations are underground. Recessed light wells open into the higher
// concourse, not the open air. Dimensions and bay spacing are modelled.
function lightWell(b:Batch,mid:number,x:number,width:number,top:number,first:boolean){
  const high=first?11.9:10.1
  const a=mid-9,z=mid+9
  if(first&&!b.kit.has(daylight))b.kit.set(daylight,new MeshBasicMaterial({color:0xc5e7ff}))
  for(const s of [-1,1]){
    const edge=x+s*width/2
    b.sweep('base',a,z,[[edge,top],[edge,high]],white)
    b.sweep('glass',a,z,[[edge-s*.31,top+1.02],[edge-s*.31,high-.49]],0x8cc0cc)
    b.sweep('steel',a,z,[[edge-s*.39,top+.89],[edge-s*.39,top+1.08],[edge,top+1.08]],trim)
    b.box('base',mid+s*9,x,(top+high)/2,width,high-top,.1,white)
    for(let d=a;d<=z;d+=3)b.box('steel',d,edge-s*.33,(top+high)/2,.09,high-top,.1,trim)
  }
  // The second terminal has an interior lighting slot below the concourse.
  b.box(first?daylight:'strip',mid,x,high,width,.06,18,first?0xffffff:0xccd6df)
  for(let d=a;d<=z;d+=3)b.box('paint',d,x,high-.17,width,.27,.13,silver)
  b.box('paint',mid,x,high-.14,.14,.3,18,silver)
}

// AREX normal/info/100/0 and /110/0, and the two platform photographs
// in docs/seoul-station-survey.md. T1 has round downlights in recessed
// coffers. T2 has paired short strips between flush panel joints.
function platform(b:Batch,st:Platform,labels:Signs,a:number,z:number,f:number,apron:Apron,bench:Bench){
  const {left,right}=apron,m=(left+right)/2,w=right-left
  const first=st.stop.code==='A10',top=f+(first?4.14:3.87)
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const ceiling=survey.ceiling??white
  const disc=survey.lights?survey.lights==='disc':first
  const half=Math.min(2.1,w*.24)
  const wells=[st.d-21,st.d+21]
  let start=a
  for(const mid of wells){
    b.sweep('base',start,mid-9,[[m-half,top],[m+half,top]],ceiling)
    lightWell(b,mid,m,half*2,top,first)
    start=mid+9
  }
  b.sweep('base',start,z,[[m-half,top],[m+half,top]],ceiling)
  for(const s of [-1,1]){
    const edge=s<0?left:right,x=edge-s*.18
    const r=m+s*half
    b.sweep('paint',a,z,[[x,f+2.95],[x,top+.1],[r,top+.1],[r,top],[x-s*.14,top],[x-s*.14,f+2.95]],silver)
    const span=Math.abs(r-x),center=(x+r)/2
    b.sweep('base',a,z,[[edge-s*.29,top-.013],[r,top-.013]],first?0x817d75:ceiling)
    if(survey.mesh){
      for(let i=0;i<=5;i++){
        const q=x-s*(.15+i*(span-.15)/5)
        b.sweep('base',a,z,[[q,top-.013],[q,top-.073],[q+.032,top-.073]],first?ceiling:trim)
      }
    }
    const pitch=first?.84:1.25
    for(let d=a+1;d<z;d+=pitch){
      b.box('base',d,center,top-.051,span,.078,first?.075:.016,first?ceiling:trim)
      if(survey.mesh&&d+pitch/2<z)b.box('base',d+pitch/2,center,top-.045,span,.064,first?.05:.012,first?ceiling:trim)
      if(d+pitch>z)continue
      if(disc){
        const at=d+pitch/4
        b.pole('steel',at,center,top-.068,.165,.108,trim)
        b.pole('lamp',at,center,top-.127,.129,.032,0xfff7e8)
      }else{
        for(const k of [-1,1]){
          const q=center+k*span*.238
          b.box('base',d+.6,q,top-.083,span*.34,.064,.113,white)
          b.box('lamp',d+.6,q,top-.119,span*.318,.022,.076,0xe4f5ff)
        }
      }
    }
    for(let d=a+1;d<z;d+=2.5)b.box('steel',d,x-s*.147,top-.47,.025,.81,.016,trim)
    for(const offset of [-44,-24,4,16,36,56]){
      const d=st.d+offset
      if(d>z-2||d<a+2)continue
      const key=offset===4?labels.exit:offset===36?labels.led:labels.platform
      const sign=x-s*1.37,h=f+2.72,l=key===labels.led?.69:.47
      if(s<0||key===labels.exit){
        b.box('rubber',d,sign,h,2.45,l+.074,.14,ink)
        for(const end of [-1,1])b.face(key,d+end*.075,sign,h,2.37,l,end<0?0:PI)
        for(const k of [-1,1])b.box('steel',d,sign+k*.83,(top+h)/2,.043,top-h,.043,trim)
      }
      b.face(labels.nameFor(s>0),d+1,x-s*.156,(top+f+2.95)/2,2.16,.44,-s*HALF)
    }
  }
  for(let i=-6;i<=6;i++){
    const d=st.d+i*10
    if(d<a+1||d>z-1)continue
    for(const s of [-1,1]){
      const x=m+s*(half+.27),h=top-f
      const detail=platformDetails(b.course.line.code,st.stop.code,-s*b.course.dir)
      const plinth=detail.baseHeight??.084
      const shell=(key:string,y:number,r:number,height:number,color:number)=>{
        if(survey.round===false)b.box(key,d,x,y,r*2,height,r*2,color)
        else b.pole(key,d,x,y,r,height,color)
      }
      shell('base',f+h/2,.46,h,survey.postColor??white)
      shell('steel',f+plinth/2,.467,plinth,detail.base??survey.base??trim)
      for(let j=1;j<5;j++)shell('steel',f+j*h/5,.463,.009,0x666763)
      b.box('base',d,x+s*.48,f+.40,.112,.19,.14,white)
      b.box('light',d,x+s*.54,f+.40,.018,.056,.089,0x62cda6)
      if(!i||Math.abs(i)===4)bench(d+3,x,-s)
    }
  }
  for(const s of [-1,1]){
    const d=st.d+s*14
    for(let i=0;i<36;i++)b.box('steel',d+s*.35*i,m,f+.081+.175*i,1.48,.173,.35,silver)
    const land=d+14.3*s
    b.box('granite',land,m,f+6.2,half*2,.2,3.4,white)
    b.box('rubber',land+1.6*s,m,f+7.48,2.35,2.36,.13,ink)
    b.face(labels.exit,land+1.49*s,m,f+8.85,2.22,.55,s>0?0:PI)
    for(const k of [-1,1]){
      const x=m+k*.8
      b.box('steel',land,m+k*1.2,f+7.42,.11,2.24,.15,trim)
      for(const h of [.08,.93]){
        b.rod(h>.5?'rubber':'steel',b.coord(d,x,f+h),b.coord(d+12.6*s,x,f+h+6.3),.064,h>.5?ink:silver,.14)
      }
      for(let i=0;i<12;i++)b.box('glass',d+s*(i+.5)*1.05,x,f+.77+i*.525,.093,.9,1.05,0x93bec9)
    }
    b.box('base',st.d+s*3,m,(f+top)/2,2.04,top-f,2.21,white)
    for(const k of [-1,1]){
      b.box('paint',st.d+s*3,m+k*1.034,f+.09,.041,.18,2.23,trim)
      b.box('paint',st.d+s*3,m+k*1.034,f+2.99,.041,.21,2.23,first?0x78afd2:trim)
      b.face(labels.map,st.d+s*3,m+k*1.06,f+1.53,2.02,.505,k*HALF)
    }
    b.box('steel',st.d+s*1.88,m,f+1.13,1.43,2.26,.073,trim)
    b.box('rubber',st.d+s*1.83,m,f+1.13,.017,2.26,.04,ink)
    b.box('light',st.d+s*1.83,m,f+2.44,.37,.128,.041,0x69e6b1)
    const end=s<0?a:z
    b.box('cement',end,m,top/2,w,top,.21,0xb6bdbe)
    b.box('steel',end-s*.13,m,f+1.09,1.27,2.18,.12,trim)
  }
}

export function airportStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,a:number,z:number,f:number,gap:number,bench:Bench){
  for(const apron of aprons)platform(b,st,labels,a,z,f,apron,bench)
  const high=6.4
  for(const s of [-1,1]){
    const track=s<0?0:gap,x=track+s*2.65,inner=track-s*st.edge
    b.sweep('cement',a,z,[[x,-.51],[x,high+.5],[inner,high+.5],[inner,f+2.95]],0x9d9c96,2)
    b.sweep('bed',a,z,[[x,-.39],[track,-.39]],0x4f4e4c,2.8)
    for(const h of [.45,.63,.81])b.sweep('steel',a,z,[[x-s*.12,h],[x-s*.24,h],[x-s*.24,h+.08]],trim)
    for(let d=st.d-60;d<=st.d+60;d+=10){
      if(d<a||d>z)continue
      b.box('base',d,(x+inner)/2,high+.23,Math.abs(x-inner),.46,.43,0x9fa4a7)
      b.box('paint',d,x-s*.12,3.19,.26,6.42,.37,trim)
      if(d<z-9){
        // High-level borrowed light on the track side is an approximation.
        // Keep the outer wall and the 6.4 m overhead support envelope intact.
        const lit=st.stop.code==='A10'&&Math.abs(d+5-st.d)<31
        const rail=x-s*.13
        b.box('paint',d+5,rail,5.25,.17,1.62,9.58,trim)
        for(let i=0;i<6;i++){
          const u=d+1.125+i*1.55
          b.box(lit?daylight:'base',u,rail-s*.105,5.25,.058,1.41,1.46,lit?0xffffff:0x778088)
          if(!lit)for(let j=0;j<5;j++)b.box('steel',u,rail-s*.14,4.75+j*.25,.046,.085,1.46,trim)
        }
      }
      b.box('lamp',d+2,x-s*.13,3.68,.1,.12,2.36,0xe8f7ff)
      b.box('steel',d+2,x-s*.1,2.52,.16,.85,3.93,ink)
      b.face(labels.nameFor(s>0),d+2,x-s*.188,2.52,3.82,.79,-s*HALF)
    }
    b.box('cement',s<0?a:z,gap/2,6.53,gap+5.3,.74,.24,0x969792)
  }
}
