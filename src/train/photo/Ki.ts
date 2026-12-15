import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {type CoachMesh,type Finish,type Surface,type V,chrome,clamp,darkGlyph,gel,glyph,ink,led,mix,paint,pane,rubber,sideAt,sides,trim} from '../geometry.ts'
import {placard} from '../printing.ts'

// Seohae 391017, Dawonsys batch. 391013 shows the window belt and
// lamp positions. 391012 shows the shape and width of the windscreen.
// https://cdn.redaily.co.kr/news/photo/202309/6519_10512_4215.png
// https://stat.ameba.jp/user_images/20231028/20/h916-kibiexp31/8e/0b/j/o0640048015356925389.jpg
// https://cphoto.asiae.co.kr/listimglink/1/2025082508104394300_1756077043.jpg
const lime=0x94d52f,white=0xf2f3f3,graphite=0x555864,navy=0x1b3458,seal=0x111921

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const b=f.floor,s=Math.sign(x),outer=sideAt(x+s*.003)
  const band=(a:number,z:number,y:number,h:number,c:number)=>m.sheet(paint,c,outer,a,b+y,z,b+h)
  const len=z1-z0,mid=(z0+z1)/2
  // Door leaves slide inside the outer skin. Paint the green surround
  // on the moving panel itself and leave the stainless kick plate exposed.
  if(Math.abs(x)<f.width/2-.01){
    band(z0,z1,.429,.59,graphite)
    band(z0,z1,.59,.77,lime)
    band(z0,z1,1.732,1.86,lime)
    for(const p of [z0,z1-.054])band(p,p+.054,.77,1.732,lime)
    return
  }
  const cab=Math.abs(z0+f.length/2-.48)<.001
  band(z0,z1,1.886,2.349,graphite)
  if(cab){
    const end=z1-.794
    band(z0,end,-.225,.213,white)
    band(z0,end,.213,.836,graphite)
    band(z0,end,1.77,1.886,graphite)
    band(end,z1,1.859,1.886,graphite)
    band(end,z1,-.225,-.041,white)
    return
  }
  if(f.doors.some(d=>Math.abs(d-f.doorWidth/2-z1)<.001)){
    band(z1,z1+f.doorWidth,1.877,2.349,graphite)
    band(z1,z1+f.doorWidth,-.22,-.012,white)
  }
  band(z0,z1,-.225,.429,white)
  band(z0,z1,.429,.811,graphite)
  band(z0,z1,1.748,1.886,graphite)
  const terminal=Math.abs(mid)>f.length/2-3.6
  const window=Math.max(0,Math.min(len-f.doorWidth-.106,terminal?1.19:2.34))
  if(window>.15){
    for(const d of sides){
      const a=mid+d*(window/2+.005)
      band(Math.min(a,mid+d*len/2),Math.max(a,mid+d*len/2),.811,1.748,graphite)
    }
    m.ring(chrome,0xd3d9dc,sideAt(x+s*.005),mid,b+1.277,window+.038,.954,.088,.019)
    if(!terminal){
      m.sticker(glyph,placard.emblem,sideAt(x+s*.007),mid,b+.622,-s*.472,.118)
      if(mid<0)m.sticker(darkGlyph,placard.number,sideAt(x+s*.006),mid,b+.283,-s*.425,.099)
    }
  }else band(z0,z1,.811,1.748,graphite)
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const b=f.floor,h=g.half,base=b-.225,top=g.eave
  const foot=b+.247,ledge=b+.642,sill=b+.872,head=b+1.891
  const paintAt=(depth=0):Surface=>(x,y)=>{
    const t=Math.abs(x/h),k=clamp((y-b)/(top-b))
    const z=-f.length/2+.128+.117*k*k
    return [x,y,mix(z,g.front,.302*t*t+.227*t**6+.471*t**19)-depth]
  }
  const S=paintAt(),cap=(x:number)=>top+(f.height-top)*Math.max(0,1-(x/h)**2)**.29
  const arc=(y:number)=>clamp((y-ledge)/(top-ledge))
  const frame=(y:number)=>1.083+.383*(1-(1-arc(y))**2.2)-.178*Math.max(0,1-arc(y)*8)**2
  const width=(y:number)=>{
    const t=clamp((y-sill)/(head-sill))
    return 1.037+.188*t-.049*Math.max(0,1-Math.min(t,1-t)*18)**2
  }
  type Edge=(y:number)=>number
  const outer=()=>h
  const row=(mat:Finish,col:number,y0:number,y1:number,edge:Edge,n=4,depth=0)=>{
    const P=paintAt(depth)
    m.patch(mat,col,(u,v)=>{
      const y=mix(y0,y1,v)
      return P((1-2*u)*edge(y),y)
    },m.detailed?42:24,n)
  }
  row(paint,white,base,foot,outer)
  const shoulder=(y:number)=>1.555-.65*((y-foot)/(ledge-foot))**2
  row(paint,graphite,foot,ledge,shoulder,9)
  row(paint,lime,ledge,sill,frame,8)
  row(pane,0x293459,sill,head,width,18)
  row(paint,seal,head,top-.103,()=>1.254)
  row(paint,lime,top-.103,top,frame)
  for(const d of sides){
    const strip=(a:number,z:number,left:Edge,right:Edge,c:number,n:number)=>{
      m.patch(paint,c,(u,v)=>{
        const y=mix(a,z,v)
        return S(d*mix(left(y),right(y),u),y)
      },6,n)
    }
    strip(ledge,top,frame,outer,navy,32)
    strip(sill,head,width,y=>width(y)+.046,seal,18)
    strip(sill,head,y=>width(y)+.046,frame,lime,18)
    const inside=paintAt(-.028)
    m.patch(trim,0x272c38,(u,v)=>{
      const y=mix(sill-.26,head+.42,v)
      return inside(d*mix(width(y),h-.075,u),y)
    },9,30)
    m.patch(rubber,seal,(u,v)=>{
      const y=mix(sill,head,v)
      return paintAt(-.029*u)(d*width(y),y)
    },1,18)
    strip(head,top-.103,()=>1.254,frame,lime,5)
    // Small fillet where the dark cab shoulders meet the grey window belt.
    strip(foot,ledge,shoulder,outer,navy,9)
    const q=frame(top)
    for(const [l,r,c] of [[0,q,lime],[q,h,navy]]){
      m.patch(paint,c,(u,v)=>{
        const x=d*mix(l,r,u)
        return S(x,mix(top,cap(x),v))
      },14,3)
    }
    // Two round projectors in a pointed charcoal recess on each side.
    const y=b+.432
    const pocket=(inset:number,depth:number,c:number)=>{
      const P=paintAt(depth)
      m.patch(trim,c,(u,v)=>{
        const a=mix(.484+inset,1.063-inset,u)
        const r=Math.min(.094,u*.265+.034,.45*(1-u)+.044)-inset
        return P(d*(a+.041*(v-.5)),y+.037*u+r*(2*v-1))
      },12,2)
    }
    pocket(0,.008,0x323946)
    pocket(.013,.017,0x0d151f)
    for(const j of [0,1]){
      const x=d*(.681+j*.218),cy=y+.016+j*.012
      const point=(k:number)=>paintAt(k)(x,cy)
      const n=m.detailed?20:10,on=!rear||j===1
      m.rod(rubber,seal,point(.017),point(.029),.078,n)
      m.rod(chrome,0xc2cace,point(.028),point(.043),.067,n,.061)
      m.rod(trim,0x323943,point(.042),point(.046),.055,n)
      m.rod(on?led:gel,on?rear?0xff1527:0xfffaec:0x55606d,point(.046),point(.053),.044,n,.039)
    }
    // Mirrored bottom pivots carry two parked blades on the single pane.
    const pivot=paintAt(.039)(d*.096,sill-.122)
    const blade=(t:number):V=>paintAt(.03)(d*(.096+t*.976),sill-.122+t*.786)
    m.rod(rubber,seal,S(d*.096,sill-.122),pivot,.042,12)
    m.rod(trim,0x232b33,pivot,blade(.53),.019,7,.011)
    m.tube(rubber,0x10171a,Array.from({length:9},(_,i)=>blade(.25+i*.092)),.013,6)
    if(m.detailed)m.rod(rubber,seal,blade(.51),blade(.65),.023,6)
  }
  row(rubber,seal,sill-.036,sill,y=>width(sill)+.038-(sill-y)*.51,1,.004)
  row(trim,0x363b47,head,head+.026,()=>1.24,1,.005)
  row(trim,0x858a91,base+.029,base+.038,outer,1,.006)
  m.patch(paint,white,(u,v)=>{
    const x=Math.sin((u-.5)*Math.PI)*h,y=cap(x)
    return [x,y,mix(S(x,y)[2],g.front,v)]
  },42,1)
  m.patch(trim,0x4d535e,(u,v)=>{
    const x=mix(-h,h,u)
    return [x,base,mix(S(x,base)[2],g.front,v)]
  },32,1)
  m.sticker(ink,placard.service,paintAt(.013),.588,b+2.066,-.446,.19)
  m.sticker(ink,placard.destination,paintAt(.013),-.324,b+2.066,-1.047,.217)
  m.sticker(glyph,placard.emblem,paintAt(.012),0,b+.435,-.55,.145)
  m.sticker(darkGlyph,rear?placard.tailNumber:placard.number,paintAt(.012),0,b+.113,rear?-.733:-.625,.148)
}
