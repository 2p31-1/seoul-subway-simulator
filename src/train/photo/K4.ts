import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {placard} from '../printing.ts'
import {alloy,chrome,clamp,gel,glyph,ink,led,mix,paint,pane,rounded,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface,type V} from '../geometry.ts'

// Dawonsys set 458. Front, side colours, light recesses and coupler cover:
// https://commons.wikimedia.org/wiki/File:서울교통공사_(신)458편성.jpg
// Roof curvature, marker lamps and glass perimeter on the sister set 454:
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_4954_seen_from_near_apartment_building.jpg
// The body dimensions come from the common shell. Contours are photo estimates.
const ivory=0xf5f4f0,mask=0x1c2530,seal=0x090e13,steel=0x787c7e

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  // The stainless sliding leaves are recessed and carry no painted bands.
  if(Math.abs(x)<f.width/2-.01)return
  const side=Math.sign(x),S=sideAt(x+side*.004),b=f.floor
  const crew=Math.abs(z0+f.length/2-.48)<.002
  const bands=(a:number,end:number)=>{
    m.sheet(paint,0x244995,S,a,b+.246,end,b+.492)
    m.sheet(paint,0xce3338,S,a,b+.544,end,b+.6)
  }
  if(crew){
    const door=z1-.794
    bands(z0+.062,door);bands(z1-.09,z1)
    // Dark wrap around the quarter window, outside the clear aperture.
    m.sheet(paint,mask,S,z0,b+1.755,door,b+1.875)
    m.quad(paint,mask,S(z0,b+.702),S(door,b+.796),S(door,b+.849),S(z0,b+.849))
    for(const z of [z0,door-.038])m.sheet(paint,mask,S,z,b+.849,z+.038,b+1.755)
    m.box(trim,0x383c41,[x+.023*side,b+1.888,door-.42],[.071,.028,.87])
    // Brushed-metal lower crew-door panel and header.
    const leaf=sideAt(x-side*.009)
    m.sheet(alloy,steel,leaf,door+.007,b-.025,z1-.097,b+.778)
    m.sheet(alloy,steel,leaf,door+.007,b+1.698,z1-.097,b+1.837)
    return
  }
  bands(z0,z1)
  if(z1-z0<.5&&z0<0){
    const mid=(z0+z1)*.5
    m.sheet(paint,0x666d72,S,z0,b+1.58,z1,b+1.868)
    m.sticker(ink,placard.operator,sideAt(x+side*.008),mid,b+.936,-side*Math.min(.344,z1-z0),.18)
  }
}

// Set 458 carries the last three digits on both sides of each cab.
function cabDigits(m:CoachMesh,f:TrainSpec,g:CarSpace,side:number,rear:boolean){
  const b=f.floor
  const S=sideAt(side*(g.half+.004)),mid=(g.front+.062+g.cabBack-.794)*.5,y=b+.073
  const first=f.doors[0]+f.doorWidth/2
  m.sheet(paint,0x666d72,S,first,b+1.58,first+.56,b+1.868)
  // Keep the accessibility sticker beside the first doors unobstructed.
  const label:Surface=(x,v)=>S(first+1.31-side*x*.56,y+v*.37)
  const pigment=0x484d50
  m.sheet(paint,pigment,label,-.185,-.144,-.156,.144)
  m.sheet(paint,pigment,label,-.273,-.049,-.127,-.009)
  m.quad(paint,pigment,label(-.273,-.009),label(-.191,.144),label(-.162,.144),label(-.242,-.009))
  for(const [i,digit] of (rear?'958':'058').split('').entries()){
    const x=.14*(i-.5)
    const bar=(l:number,y:number,r:number,h:number)=>m.sheet(paint,pigment,label,x+l,y,x+r,h)
    bar(-.056,.108,.056,.144)
    bar(-.056,-.144,.056,-.108)
    if(digit!=='0')bar(-.056,-.018,.056,.018)
    bar(.032,-.108,.056,digit==='5'?0:.108)
    bar(-.056,digit==='5'||digit==='9'?0:-.108,-.032,.108)
  }
  for(const [i,digit] of (rear?'958':'058').split('').entries()){
    const z=mid+side*(1-i)*.141
    if(digit==='5'){
      const outline=[[.059,.138],[-.054,.138],[-.054,.011],[.04,.011],[.059,-.01],[.059,-.118],[.04,-.138],[-.059,-.138]]
      m.tube(paint,0x484d50,outline.map(([u,v])=>S(z-side*u,y+v)),.012,5)
    }else if(digit==='9'){
      m.ring(paint,0x484d50,S,z,y+.069,.124,.153,.039,.021)
      m.sheet(paint,0x484d50,S,z-side*.062,y-.144,z-side*.041,y+.07)
      m.sheet(paint,0x484d50,S,z-.046,y-.144,z+.046,y-.123)
    }else{
      m.ring(paint,0x484d50,S,z,y,.124,.291,.039,.021)
      if(digit==='8')m.sheet(paint,0x484d50,S,z-.05,y-.01,z+.05,y+.01)
    }
  }
}

function lamps(m:CoachMesh,S:(depth:number)=>Surface,s:number,b:number,rear:boolean){
  // Four lenses sit in a swept pocket. Its inboard tip drops towards the
  // lower edge of the mask, while the outer edge follows the cheek radius.
  const pocket=(depth:number,scale:number):Surface=>(u,v)=>{
    const a=(u-.5)*scale+.5,t=(v-.5)*scale+.5
    return S(depth)(s*mix(.92+.186*t,1.406+.012*t,a),b+mix(.173+.225*a,.676+.018*a,t))
  }
  const outline=rounded(.5,.5,1,1,.138,4)
  const layer=(mat:Finish,col:number,depth:number,scale:number,inner:number)=>{
    const contour=(w:number)=>outline.map(([x,y])=>pocket(depth,w)(x,y))
    m.loft(mat,col,contour(scale),contour(inner),true)
  }
  layer(paint,0xd8d9d4,.009,1.14,.988)
  layer(trim,0x696e6c,.014,1.015,.947)
  layer(chrome,0xbec4c1,.021,.97,.83)
  layer(rubber,seal,.027,.85,.746)
  m.patch(gel,0x31474d,pocket(.031,.764),6,3)
  for(const row of [0,1])for(const col of [0,1]){
    const marker=col===1,on=marker===rear
    const x=s*(1.137+.12*col+.021*row),y=b+.427+.049*col+row*.105
    const color=on?(marker?0xff2332:0xfff8df):marker?0x6e2728:0x607477
    m.round(chrome,0x999f99,S(.047),x,y,.114,.098,.027,3)
    m.round(gel,color,S(.054),x,y,.094,.078,.024,3)
    if(on){
      m.rod(led,color,S(.056)(x,y),S(.065)(x,y),.031,10)
      if(!m.distant)m.sticker(pane,[rear?4:2,0,1,1],S(.08),x,y,.32,.22)
    }
  }
  if(!m.distant)for(const [u,v] of [[.03,.05],[.53,.05],[.96,.07],[.95,.93],[.51,.95],[.06,.92]]){
    m.rod(trim,0x464c4d,pocket(.021,.93)(u,v),pocket(.029,.93)(u,v),.006,6)
  }
}

function apron(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const z=-f.length/2,h=g.half,y=f.floor-.37
  m.box(rubber,0x101519,[0,y-.028,z+.46],[2.58,.47,.31])
  for(const s of sides){
    const upper:V[]=[[s*1.02,y+.151,z+.121],[s*1.31,y+.151,z+.176],
      [s*1.494,y+.151,z+.245],[s*h,y+.151,z+.41],[s*h,y+.151,z+.89]]
    const bottom:V[]=[[s*1.18,y-.052,z+.207],[s*1.29,y-.136,z+.234],
      [s*1.448,y-.143,z+.29],[s*(h-.027),y-.136,z+.463],[s*(h-.023),y-.077,z+.879]]
    m.loft(paint,ivory,upper,bottom)
    m.loft(trim,0x464745,bottom,bottom.map(([x,t,d])=>[x,t-.017,d+.024]))
    const x=.748*s
    m.housing(trim,0x4e4945,[x,y,z+.147],[.38,.235,.56],.044)
    m.rod(alloy,0x676361,[x,y,z-.091],[x,y,z-.212],.104,10)
    for(let j=0;j<5;j++)m.box(trim,0x25292e,[x,y-.105+j*.053,z-.23],[.434,.033,.137])
    m.box(alloy,0x575754,[x,y,z-.173],[.427,.26,.048])
    m.rod(trim,steel,[s*1.111,y+.04,z+.11],[s*1.111,y-.087,z+.11],.025)
    m.tube(rubber,0x242426,[[s*.177,y,z-.074],[s*.292,y-.264,z-.036],
      [s*.54,y-.36,z+.06],[s*.897,y-.31,z+.156],[s*1.111,y-.087,z+.11]],.018)
  }
  // Shank, folding dust boot and the hose hanging under the knuckle.
  m.rod(alloy,0x635e53,[0,y,z+.33],[0,y,z-.189],.142,14)
  for(const d of [.17,.029,-.109])m.rod(trim,steel,[0,y,z+d],[0,y,z+d-.028],.172,12)
  m.housing(rubber,0x232327,[0,y,z-.21],[.424,.306,.281],.062)
  for(let i=0;i<3;i++)m.tube(rubber,0x383536,[[-.185,y-.09+i*.092,z-.353],
    [-.047,y-.119+i*.092,z-.373],[.094,y-.074+i*.089,z-.361],[.177,y-.084+i*.091,z-.349]],.012)
  m.tube(trim,0xb19971,[[.142,y+.082,z-.09],[.308,y+.024,z-.096],
    [.517,y-.18,z-.042],[.738,y-.271,z+.047],[1.092,y-.163,z+.093]],.012)
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,b=f.floor,base=b-.225,z=-f.length/2+.064
  const S=(depth=0):Surface=>(x,y)=>{
    const a=Math.abs(x)/h,t=clamp((y-b)/2.6)
    return [x,y,z+.19*t+.081*a*a+.132*a**10+.041*clamp((b-y)/.225)-depth]
  }
  const n=m.distant?8:16
  // Each row defines the lower edge of a strip, the outer frit and the
  // transparent opening. No opaque surface is placed behind the windscreen.
  const rows=[
    [-.225,0,0],[.009,0,0],[.025,.662,0],[.046,.722,0],[.105,.777,0],
    [.652,1.025,0],[.761,1.097,0],[.872,1.233,0],
    [.903,1.293,.948],[.955,1.389,1.067],[1.064,1.496,1.156],
    [1.21,h,1.197],[1.756,h,1.246],[1.859,h,1.219],
    [1.908,1.556,1.152],[1.913,1.555,0],[2.012,1.536,0],[2.109,1.499,0],
    [2.19,1.45,0],[2.253,1.393,0]
  ]
  const crown=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.34
  for(const s of sides){
    for(let i=1;i<rows.length;i++){
      const [lo,q0,w0]=rows[i-1],[hi,q1,w1]=rows[i]
      const segment=(mat:Finish,color:number,l:number,r:number,t:number,u:number,count:number)=>{
        if(l===r&&t===u)return
        m.patch(mat,color,(x,y)=>S()(s*mix(mix(l,r,x),mix(t,u,x),y),b+mix(lo,hi,y)),count,1)
      }
      segment(pane,0x152830,0,w0,0,w1,n)
      segment(paint,mask,w0,q0,w1,q1,n)
      segment(paint,ivory,q0,h,q1,h,6)
      if(w0&&w1)m.rod(rubber,seal,S(.007)(s*w0,b+lo),S(.007)(s*w1,b+hi),.016,7)
    }
    const top=(x:number)=>crown(x)-.047-(crown(1.393)-.047-b-2.253)*clamp((x-.87)/.523)**3
    // The outermost strip converges onto a single point. An explicit
    // normal there avoids a triangular shadow at the top of each cheek.
    for(let i=0;i<n;i++){
      const x=i*1.393/n,r=(i+1)*1.393/n
      m.quad(paint,mask,S()(s*x,b+2.253),S()(s*r,b+2.253),S()(s*r,top(r)),S()(s*x,top(x)))
    }
    m.patch(paint,ivory,(u,v)=>S()(s*u*1.393,mix(top(1.393*u),crown(1.393*u),v)),n,1)
    m.patch(paint,ivory,(u,v)=>{
      const x=mix(1.393,h,u)
      return S()(s*x,mix(b+2.253,crown(x),v))
    },6,1)
    for(const [lo,hi,loSide,hiSide,col] of [[base,b,base,b,ivory],[b,b+1.21,b,b+.702,ivory],
      [b+1.21,b+1.859,b+.702,b+1.875,mask],[b+1.859,g.eave,b+1.875,g.eave,ivory]]){
      m.patch(paint,col,(u,v)=>{
        const y=mix(mix(lo,hi,v),mix(loSide,hiSide,v),u)
        return [s*h,y,mix(S()(s*h,y)[2],g.front,u)]
      },1,3)
    }
    lamps(m,S,s,b,rear)
    if(!m.distant&&f.number==='4058')cabDigits(m,f,g,s,rear)
  }
  m.patch(paint,ivory,(u,v)=>{
    const x=h*Math.sin(Math.PI*(u-.5)),y=crown(x)
    return [x,y,mix(S()(x,y)[2],g.front,v)]
  },2*n,1)
  m.patch(trim,0x31373c,(u,v)=>{
    const x=mix(-h,h,u)
    return [x,base,mix(S()(x,base)[2],g.front,v)]
  },2*n,1)
  function sign(rect:Rect,y:number,w:number,height:number,finish:Finish){
    const [a,b,width,hh]=rect,p=S(.011)
    for(let j=0;j<n;j++){
      const x=w*(.5-j/n),r=x-w/n
      m.card(finish,[a+j*width/n,b,width/n,hh],p(x,y+height/2),p(r,y+height/2),p(r,y-height/2),p(x,y-height/2))
    }
  }
  sign(placard.destination,b+2.083,1.625,.237,ink)
  sign(placard.emblem,b+.464,.833,.155,glyph)
  sign(rear?placard.tailNumber:placard.number,b+.178,rear?.625:.39,.118,glyph)
  for(const [y,w] of [[.902,.949],[1.909,1.152]]){
    m.tube(rubber,seal,Array.from({length:13},(_,i)=>S(.008)(w*(i-6)/6,b+y)),.014)
  }
  const p=S(.055)
  for(const s of sides){
    const x=s===1?.754:.041,blade=.443*s
    m.rod(trim,0x363739,S()(x,b+.793),p(x,b+.793),.041,10)
    m.rod(rubber,seal,p(x,b+.793),p(blade,b+.968),.014,7)
    m.rod(trim,mask,p(x+.029,b+.791),p(blade+.028,b+.948),.01,6)
    m.tube(rubber,seal,[p(blade-.407,b+.985),p(blade,b+.955),p(blade+.407,b+.972)],.013)
    if(!m.distant){
      const linkage=S(.07)
      m.rod(chrome,0x84898b,linkage(blade-.091,b+.983),linkage(blade+.087,b+.948),.008,6)
      m.rod(alloy,steel,p(blade,b+.955),linkage(blade,b+.955),.018,8)
    }
  }
  apron(m,f,g)
}
