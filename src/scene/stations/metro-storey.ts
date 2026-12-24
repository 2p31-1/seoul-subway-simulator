import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'
import {railCrosshead,railFoot} from '../rail-ground.ts'
import {vergeLand} from '../verge.ts'

// Lines 3 and 4 run high above the street at these stations. The ticket hall
// takes the storey under the platforms. At Buramsan and Sanggye the street
// level is walled in as well; elsewhere it stays open between the columns.
// Colours, the window band and the arched doors are read off the photographs in
// docs/seoul-concourse.md. Lengths, spacing and thicknesses are estimates.
type Storey={
  /** Ends of the closed storey from the middle of the platforms. The hall lies
   * towards the end of the line in both directions. Without a storey only the
   * piers are drawn. */
  span?:readonly [number,number]
  /** Top of the panels outside the platform wall. */
  upper?:number
  skin:'wall-upright'|'wall-course'|'wall-wide';color:number;glass:number;frame:number
  /** Stripe along the foot of the upper wall. */
  stripe?:number
  posts:'round'|'square'|'single';post:number;pitch:number;hazard?:boolean
  /** Wall at street level, set back from the edge by this much. */
  street?:{back:number;wall:number;door:'arch'|'glass'}
}
const storeys:Readonly<Record<string,Storey>>={
  // Buramsan (#28447, #28470, #36032, #21056): white panels over a blue
  // stripe, a slatted soffit and glazed doors between clad round columns.
  'K4/409':{span:[-84,84],upper:2.02,skin:'wall-wide',color:0xe6e8e8,glass:0x6d8f8d,frame:0xd5d8d8,stripe:0x4f97cf,
    posts:'round',post:0xc9c3b4,pitch:12,street:{back:3.2,wall:0xd9d8d2,door:'glass'}},
  // Sanggye (#21393, #28448, #1384, #1431): white tiles down to the street,
  // teal glazing and low arches. The outer bays stand on single piers.
  'K4/410':{span:[-78,78],upper:1.96,skin:'wall-upright',color:0xe2e1dc,glass:0x4e8f96,frame:0x4c4f50,
    posts:'single',post:0xaaa79f,pitch:18,street:{back:0,wall:0xe0dfd9,door:'arch'}},
  // Nowon (#1383, #24607): grey panels on pairs of square columns.
  'K4/411':{span:[-14,42],upper:2.14,skin:'wall-wide',color:0xaaa49a,glass:0x5f8a88,frame:0x3f7f78,stripe:0x3f6fa3,
    posts:'square',post:0xb3ada1,pitch:13.5},
  // Dongjak (#1413): white panels and teal glazing on rows of round concrete
  // columns with striped feet, open to the river path.
  'K4/431':{span:[-60,60],upper:1.98,skin:'wall-wide',color:0xe3e5e4,glass:0x4f9aa2,frame:0xc9cdcd,
    posts:'round',post:0xa9a59b,pitch:9.5,hazard:true},
  // Changdong (#25562, #19145): pale walls and broad single piers under the deck.
  'K4/412':{upper:2.02,skin:'wall-wide',color:0xd9d9d4,glass:0,frame:0,posts:'single',post:0xaaa69d,pitch:19},
  // Jichuk (#34451, #39451): a low deck on posts with striped feet. No
  // photograph shows the outside of the hall, so it is plain concrete.
  'K3/319':{span:[-14,40],skin:'wall-wide',color:0xc3c0b8,glass:0x6f8a8c,frame:0x8d9292,
    posts:'square',post:0xb5b1a8,pitch:13.5,hazard:true}
}
export const metroStorey=(line:string,code:string)=>/^K[34]S?$/.test(line)?storeys[line.slice(0,2)+'/'+code]:undefined
/** Height of the floor plate, and of its lower side. */
const plate=-4.9,soffit=-5.62,deck=-1.36
/** The window band, level with the one in the hall. */
const sill=-3.94,head=-2.38

export function buildMetroStorey(b:Batch,st:Platform,row:Storey,lo:number,hi:number,a:number,z:number){
  const c=b.course,land=vergeLand.get(c),{span}=row,[from,to]=span?span.map(d=>st.d+d):[Infinity,Infinity]
  const l=lo-.045,r=hi+.045,mid=(lo+hi)/2,pitch=finishPitch[row.skin]
  const clear=(d:number,x:number,reach:number)=>{
    if(!land?.railPierClear)return true
    const p=c.place(d,x*c.layoutSign(d))
    return land.railPierClear(p.x,p.z,reach)
  }
  if(span){
    b.sweep('cement',from,to,[[lo,soffit],[lo,plate],[hi,plate],[hi,soffit],[lo,soffit]],0x9b9992,2.2)
    for(const [x,s] of [[l,-1],[r,1]] as const){
      b.sweep(row.skin,from,to,[[x,soffit-.06],[x,sill]],row.color,pitch)
      b.sweep(row.skin,from,to,[[x,head],[x,deck]],row.color,pitch)
      b.sweep('glass',from,to,[[x-s*.05,sill],[x-s*.05,head]],row.glass)
      b.sweep('base',from,to,[[x,soffit-.06],[x-s*.3,soffit-.06]],0xcfcfca)
      for(const h of [sill,head])b.sweep('paint',from,to,[[x-s*.06,h+.05],[x+s*.03,h+.05],[x+s*.03,h-.05],[x-s*.06,h-.05]],row.frame)
      const n=Math.round((to-from)/2.4)
      for(let i=0;i<=n;i++)b.box('paint',from+(to-from)*i/n,x-s*.02,(sill+head)/2,.08,head-sill,i%4?.07:.7,i%4?row.frame:row.color)
      if(row.stripe!==undefined)b.sweep('paint',from,to,[[x+s*.035,-1.5],[x+s*.035,-1.16]],row.stripe)
    }
    for(const d of [from,to])b.box('base',d,mid,(soffit+deck)/2,r-l,deck-soffit,.18,row.color)
  }
  // Large panels cover the foot of the platform wall, which has the tiles of
  // the platform on its inner side only.
  if(row.upper!==undefined)for(const [x,s] of [[l,-1],[r,1]] as const)
    b.sweep('wall-wide',a,z,[[x+s*.02,-1.44],[x+s*.02,row.upper]],row.color,2.4)
  // Piers carry the floor plate, or the deck itself beyond the closed storey.
  const n=Math.round((z-a)/row.pitch),step=(z-a)/n,wide=hi-lo,edge=wide/2-.95
  const offsets=row.posts==='single'?[0]:[-edge,edge]
  for(let i=0;i<n;i++){
    const at=a+(i+.5)*step,inside=at>from+.6&&at<to-.6,top=inside?soffit:deck
    // A post that would stand in a carriageway moves along the line. At Nowon a
    // street runs below, and the beam reaches out to the pavement beyond it.
    // Beside the river road of Dongjak the posts stand further in.
    let d=at,feet:number[]=[]
    for(const t of [0,-2.5,2.5,-5,5]){
      d=at+t
      if((d>from+.6&&d<to-.6)!==inside)continue
      feet=offsets.flatMap(o=>[0,.8,1.6,2.4,3.2,-1.2,-2.4,-3.6].map(q=>o+Math.sign(o)*q).filter(q=>clear(d,mid+q,.9)).slice(0,1))
      if(feet.length===offsets.length)break
    }
    if(feet.length<offsets.length)continue
    const single=row.posts==='single',u=single?-wide*.31:Math.min(.2-wide/2,feet[0]-.75),v=single?wide*.31:Math.max(wide/2-.2,feet[1]+.75)
    const under=railCrosshead(b,d,mid+(u+v)/2,top,v-u,.9,1.7,0xa8a59c)
    for(const o of feet){
      const x=mid+o,foot=Math.min(under-.6,railFoot(c,d,x,-16,1.6,1.6)),h=under-foot
      if(row.posts==='square')b.box('column',d,x,foot+h/2,1.3,h,1.3,row.post)
      else b.pole(row.posts==='round'?'base':'column',d,x,foot+h/2,row.posts==='round'?.82:1.05,h,row.post)
      // Yellow bands on black around the foot.
      if(row.hazard){
        const g=railFoot(c,d,x,-16.8)+.8,w=row.posts==='square'?1.33:1.67
        for(const [y,h,o,color] of [[.8,1.6,0,0x2c2b29],[.6,.4,.02,0xd9b13a],[1.4,.4,.02,0xd9b13a]] as const)
          if(row.posts==='square')b.box('paint',d,x,g+y,w+o,h,w+o,color)
          else b.pole('paint',d,x,g+y,(w+o)/2,h,color)
      }
    }
    // The flared head of a single pier.
    if(single)b.box('cement',d,mid,under-.35,wide*.34,.7,1.7,0xa8a59c)
  }
  const {street}=row
  if(!street)return
  // Cross walls close the street level at both ends.
  for(const d of [from+.12,to-.12]){
    const u=lo+street.back,v=hi-street.back,n=4,w=(v-u)/n
    for(let i=0;i<n;i++){
      const x=u+(i+.5)*w
      if(![-.5,0,.5].every(t=>clear(d,x+t*w,.35)))continue
      const low=railFoot(c,d,x,st.platformDepth!-.8,w,.3)
      if(soffit-low>3)b.box('base',d,x,(low+soffit)/2,w,soffit-low,.24,street.wall)
    }
  }
  // Bays of the street wall leave out whatever runs across below.
  const bays=Math.round((to-from)/6),bay=(to-from)/bays,top=soffit
  for(const s of [-1,1])for(let i=0;i<bays;i++){
    const d=from+(i+.5)*bay,x=s<0?lo+street.back:hi-street.back
    if(![-.5,0,.5].every(t=>clear(d+t*bay,x,.35)))continue
    const base=railFoot(c,d,x,st.platformDepth!-.8,.3,bay)+.8,low=base-.8
    if(top-base<2.6)continue
    // Two doors on each side near the middle of the station.
    const door=[Math.floor(bays/2)-3,Math.floor(bays/2)+3].includes(i),high=Math.min(base+(street.door==='arch'?2.75:3.3),top-.3)
    const solid=(u:number,v:number,p:number,q:number,color=street.wall,key='base',w=.24)=>b.box(key,d+(u+v)/2,x,(p+q)/2,w,q-p,v-u,color)
    if(!door){
      if(street.door==='arch'){solid(-bay/2,bay/2,low,top);continue}
      // Shop windows under a plain band.
      solid(-bay/2,bay/2,low,base+.5);solid(-bay/2,bay/2,high,top)
      b.box('glass',d,x,(base+.5+high)/2,.05,high-base-.5,bay,0x7f9496)
      for(const t of [-.5,0,.5])b.box('paint',d+t*bay,x,(base+high)/2,.12,high-base,.1,0xb9b9b4)
      continue
    }
    const half=2.35
    for(const t of [-1,1])b.box('base',d+t*(half+bay/2)/2,x,(low+high)/2,.24,high-low,bay/2-half,street.wall)
    solid(-bay/2,bay/2,high,top)
    if(street.door==='arch')for(const t of [-1,1]){
      // Haunches make the flat head read as the low arch of the photograph.
      b.box('base',d+t*(half-.3),x,high-.13,.24,.26,.6,street.wall)
      b.box('base',d+t*(half-.85),x,high-.06,.24,.12,.5,street.wall)
    }else for(const t of [-half,-.8,.8,half])b.box('paint',d+t,x,(base+high)/2,.1,high-base,.09,0xb9b9b4)
    // Dark name band over the doors, without lettering.
    b.box('base',d,x+s*.16,high+.32,.1,.3,5.2,0x4a4543)
  }
}
